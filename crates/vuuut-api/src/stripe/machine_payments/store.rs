//! Atomic durable nonce storage for the native MPP SDK.
use mpp::store::{
    AtomicStore, Change, PutOptions, ReplayMarker, Store, StoreError, UpdateFn, DEFAULT_MAX_UPDATE_ATTEMPTS,
};
use serde_json::{json, Value};
use std::{
    future::Future,
    pin::Pin,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
type Response<'a, T> = Pin<Box<dyn Future<Output = Result<T, StoreError>> + Send + 'a>>;
#[derive(Clone)]
/// The site's own database as an MPP replay store — `Db`, whichever
/// engine the site runs on. Named for the interface it implements rather
/// than an engine it stopped being tied to.
pub struct DbStore(pub vuuut_db::Db);
fn error(error: sqlx::Error) -> StoreError {
    StoreError::Internal(error.to_string())
}
fn canonical(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let sorted: std::collections::BTreeMap<_, _> = map.into_iter().map(|(k, v)| (k, canonical(v))).collect();
            Value::Object(sorted.into_iter().collect())
        }
        Value::Array(values) => Value::Array(values.into_iter().map(canonical).collect()),
        other => other,
    }
}
fn encoded(value: Value) -> String {
    canonical(value).to_string()
}
/// The `type` of a value stored with an expiry, the record the SDK's own SQL
/// store writes: `{"expires": <Unix ms>, "type": …, "value": …}`.
const EXPIRING: &str = "mppx:expiring";
fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}
/// The value a stored row stands for: `None` once it has expired, whether it
/// was put with a TTL or is a replay marker past its own expiry.
fn decoded(raw: &str) -> Result<Option<Value>, StoreError> {
    let mut value: Value = serde_json::from_str(raw).map_err(|e| StoreError::Serialization(e.to_string()))?;
    if value.get("type").and_then(Value::as_str) == Some(EXPIRING) {
        let live = value.get("expires").and_then(Value::as_f64).is_some_and(|at| at > now_ms() as f64);
        return Ok(if live { value.get_mut("value").map(Value::take) } else { None });
    }
    let expired = ReplayMarker::from_value(&value).is_some_and(|marker| marker.expires <= now_ms());
    Ok((!expired).then_some(value))
}
impl DbStore {
    async fn read(&self, key: &str) -> Result<Option<String>, StoreError> {
        sqlx::query_scalar("SELECT value FROM machine_payment_replay_store WHERE `key`=?")
            .bind(key)
            .fetch_optional(&self.0)
            .await
            .map_err(error)
    }
    /// Writes `raw` only while the row still holds what was read: `false`
    /// when another request got there first. One statement each, so two
    /// requests can never both succeed.
    async fn swap(&self, key: &str, expected: Option<&str>, raw: Option<String>) -> Result<bool, StoreError> {
        let changed = match (expected, raw) {
            (None, None) => return Ok(true),
            (None, Some(raw)) => {
                sqlx::query(vuuut_db::dialect::sql(
                    "INSERT OR IGNORE INTO machine_payment_replay_store (`key`,value) VALUES (?,?)",
                ))
                .bind(key)
                .bind(raw)
                .execute(&self.0)
                .await
            }
            (Some(expected), Some(raw)) => {
                sqlx::query("UPDATE machine_payment_replay_store SET value=? WHERE `key`=? AND value=?")
                    .bind(raw)
                    .bind(key)
                    .bind(expected)
                    .execute(&self.0)
                    .await
            }
            (Some(expected), None) => {
                sqlx::query("DELETE FROM machine_payment_replay_store WHERE `key`=? AND value=?")
                    .bind(key)
                    .bind(expected)
                    .execute(&self.0)
                    .await
            }
        };
        Ok(changed.map_err(error)?.rows_affected() == 1)
    }
}
impl Store for DbStore {
    fn get(&self, key: &str) -> Response<'_, Option<Value>> {
        let key = key.to_owned();
        Box::pin(async move { Ok(self.read(&key).await?.as_deref().map(decoded).transpose()?.flatten()) })
    }
    fn put(&self, key: &str, value: Value, options: PutOptions) -> Response<'_, ()> {
        let key = key.to_owned();
        Box::pin(async move {
            let value = match options.ttl {
                None => value,
                Some(ttl) if ttl.is_zero() => {
                    return Err(StoreError::Internal("a stored value's lifetime must be above zero".into()))
                }
                Some(ttl) => {
                    let expires = now_ms().saturating_add(ttl.as_millis().try_into().unwrap_or(u64::MAX));
                    json!({"expires": expires, "type": EXPIRING, "value": value})
                }
            };
            sqlx::query(vuuut_db::dialect::sql("INSERT INTO machine_payment_replay_store (`key`,value) VALUES (?,?) ON CONFLICT(`key`) DO UPDATE SET value=excluded.value")).bind(key).bind(encoded(value)).execute(&self.0).await.map_err(error)?;
            Ok(())
        })
    }
    fn delete(&self, key: &str) -> Response<'_, ()> {
        let key = key.to_owned();
        Box::pin(async move {
            sqlx::query("DELETE FROM machine_payment_replay_store WHERE `key`=?")
                .bind(key)
                .execute(&self.0)
                .await
                .map_err(error)?;
            Ok(())
        })
    }
}
/// Replay claims (`try_claim`, `release_claim`) are the SDK's defaults, built
/// on this one method.
impl AtomicStore for DbStore {
    fn update_raw<'a>(&'a self, key: &'a str, f: &'a mut UpdateFn<'a>) -> Response<'a, ()> {
        Box::pin(async move {
            for attempt in 0..DEFAULT_MAX_UPDATE_ATTEMPTS {
                let raw = self.read(key).await?;
                let next = match f(raw.as_deref().map(decoded).transpose()?.flatten()) {
                    Change::Noop { .. } => return Ok(()),
                    Change::Set { value, .. } => Some(encoded(value)),
                    Change::Delete { .. } => None,
                };
                if self.swap(key, raw.as_deref(), next).await? {
                    return Ok(());
                }
                // Lost to another request. The clock's low digits keep two
                // losers from trying again in step.
                let jitter =
                    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| u64::from(d.subsec_micros()) % 10);
                tokio::time::sleep(Duration::from_millis(jitter + 2 * (attempt as u64).min(10))).await;
            }
            Err(StoreError::UpdateConflict {
                store: "Vuuut store".into(),
                key: key.into(),
                attempts: DEFAULT_MAX_UPDATE_ATTEMPTS,
            })
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use mpp::store::{release_claim, try_claim, AtomicStoreExt};
    #[tokio::test]
    async fn replay_reservations_and_cas_are_atomic() {
        // Through `connect_test`, not a hand-built `:memory:` pool: the
        // dialect translator reads a process-global engine, so a test with
        // its own SQLite pool would be translated for whichever engine
        // another test opened first — `INSERT IGNORE` on SQLite is a syntax
        // error. The migrations create this table; the explicit `CREATE
        // TABLE` below would fail as a duplicate.
        let test_db = vuuut_db::pool::connect_test().await.unwrap();
        let db = test_db.pool();
        let store = DbStore(db);
        let hour = now_ms() + 3_600_000;
        assert!(try_claim(&store, "nonce", hour, Some("first")).await.unwrap());
        assert!(!try_claim(&store, "nonce", hour, Some("second")).await.unwrap());
        // Only the request that made a claim may give it back.
        release_claim(&store, "nonce", "second").await.unwrap();
        assert!(!try_claim(&store, "nonce", hour, None).await.unwrap());
        release_claim(&store, "nonce", "first").await.unwrap();
        assert!(try_claim(&store, "nonce", hour, None).await.unwrap());

        // A claim an older version recorded, as a bare `true`, still counts.
        store.put("old", json!(true), PutOptions::default()).await.unwrap();
        assert!(!try_claim(&store, "old", hour, None).await.unwrap());

        // Of many requests with one nonce, exactly one gets it.
        let tries = futures::future::join_all((0..12).map(|_| try_claim(&store, "race", hour, None))).await;
        assert_eq!(tries.into_iter().filter(|won| *won.as_ref().unwrap()).count(), 1);

        // And counting at once loses no count.
        let adds = (0..6).map(|_| {
            store.update("count", |now| Change::set(json!(now.and_then(|n| n.as_u64()).unwrap_or(0) + 1), ()))
        });
        for added in futures::future::join_all(adds).await {
            added.unwrap();
        }
        assert_eq!(store.get("count").await.unwrap(), Some(json!(6)));
        store.delete("count").await.unwrap();
        assert_eq!(store.get("count").await.unwrap(), None);
    }

    #[tokio::test]
    async fn a_value_with_a_lifetime_is_gone_after_it() {
        let test_db = vuuut_db::pool::connect_test().await.unwrap();
        let store = DbStore(test_db.pool());
        store.put("short", json!({"a":1}), PutOptions::with_ttl(Duration::from_millis(400))).await.unwrap();
        assert_eq!(store.get("short").await.unwrap(), Some(json!({"a":1})));
        tokio::time::sleep(Duration::from_millis(500)).await;
        assert_eq!(store.get("short").await.unwrap(), None);
        // Its row is still there; a new claim takes it over.
        assert!(try_claim(&store, "short", now_ms() + 60_000, None).await.unwrap());
        assert!(!try_claim(&store, "short", now_ms() + 60_000, None).await.unwrap());
        assert!(store.put("none", json!(1), PutOptions::with_ttl(Duration::ZERO)).await.is_err());
    }
}
