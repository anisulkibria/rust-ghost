//! A staging copy has the real site's keys and members, and uses neither.
//!
//! A test program of its own: the switch is thrown once for a whole process.
use serde_json::json;

#[tokio::test]
async fn a_staging_copy_sends_nothing_and_charges_nobody() {
    let db = vuuut_db::pool::connect_in_memory().await.unwrap();
    let settings = vuuut_db::SettingsCache::load(&db).await.unwrap().with_overrides([
        ("stripe_secret_key".to_string(), json!("sk_live_real")),
        ("stripe_publishable_key".to_string(), json!("pk_live_real")),
    ]);
    assert!(vuuut_payments::StripeConfig::from_settings(&settings).is_some());
    vuuut_core::staging::from_host(&json!({}));
    assert!(!vuuut_core::staging::on(), "an ordinary hosted site is not a copy");

    vuuut_core::staging::from_host(&json!({"staging": {"of": "https://ada.example"}}));
    assert_eq!(vuuut_core::staging::of(), Some("https://ada.example"));
    assert!(vuuut_payments::StripeConfig::from_settings(&settings).is_none(), "the keys are there and unused");
    let mail = vuuut_mail::MailConfig::from_settings(&settings, "Ada", "https://ada.example");
    let message = vuuut_mail::Message {
        to: "member@example.com".into(),
        subject: "Hi".into(),
        html: String::new(),
        text: "Hi".into(),
    };
    let e = vuuut_mail::send(&mail, &message).await.unwrap_err();
    assert_eq!(e.message(), vuuut_core::staging::REFUSED);
}
