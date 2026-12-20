//! Invoices & packing slips as PDF.
//!
//! * `/vuuut/ecom/orders/{id}/invoice.pdf` and `…/packing-slip.pdf` — one
//!   order. The first invoice for an order gives it the next invoice number,
//!   for good, and says so on the order's timeline.
//! * `/vuuut/ecom/orders/documents.pdf?kind=invoice|packing-slip` — many
//!   orders in one file: the ticked ones, or else everything in the list's
//!   current view and search (up to [`BULK_MAX`]).
//! * `/vuuut/ecom/settings/documents/` — the letterhead, numbering, paper and
//!   what goes on each document; Administrator only. `…/preview.pdf` draws
//!   the latest order without giving it a number.
//!
//! The drawing is `vuuut_api::ecom_pdf`; the rules `vuuut_core::ecom_docs`.

use super::*;
use vuuut_api::ecom_pdf::{self as pdf, Kind};
use vuuut_core::ecom_docs::{self as docs, DocSettings};

const DOCS: &str = "/vuuut/ecom/settings/documents/";
const BULK_MAX: i64 = 200;

fn kind_of(s: &str) -> Option<Kind> {
    match s {
        "invoice" => Some(Kind::Invoice),
        "packing-slip" => Some(Kind::PackingSlip),
        _ => None,
    }
}

fn actor_name(a: &Actor) -> String {
    a.user.name.clone().or_else(|| a.user.email.clone()).unwrap_or_default()
}

/// One order's invoice or packing slip, opened in the browser's viewer.
pub(crate) async fn order_document(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path((id, file)): Path<(String, String)>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(kind) = file.strip_suffix(".pdf").and_then(kind_of) else {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    };
    let Some(o) = valid_id(&id).then_some(()).and(repo::find_order(&state.db, &id).await) else {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    };
    let bytes = pdf::build(&state, kind, std::slice::from_ref(&o), &actor_name(&actor)).await;
    let inv = if kind == Kind::Invoice { repo::invoice_for(&state.db, &o.id).await } else { None };
    pdf::response(bytes, &pdf::download_name(kind, &o, inv.as_ref()), true)
}

/// Many orders in one PDF.
pub(crate) async fn orders_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<Vec<(String, String)>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Editor, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let get = |k: &str| q.iter().find(|(key, _)| key == k).map(|(_, v)| v.as_str()).unwrap_or("");
    let Some(kind) = kind_of(get("kind")) else {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    };
    let ids: Vec<&str> = q
        .iter()
        .filter(|(k, _)| k == "id")
        .map(|(_, v)| v.as_str())
        .filter(|v| valid_id(v))
        .take(BULK_MAX as usize)
        .collect();
    let mut orders: Vec<repo::Order> = Vec::new();
    if ids.is_empty() {
        // Nothing ticked: what the list shows. A cancelled order gets no
        // invoice number this way, and a slip only when there is something
        // to pack.
        let view = get("view");
        let view = if ["all", "unfulfilled", "unpaid", "open", "archived", "cancelled"].contains(&view) {
            view
        } else {
            "all"
        };
        let query: String = get("q").chars().take(100).collect();
        let terms = rules::search_terms(&query);
        let (found, _) = repo::browse_orders(
            &state.db,
            &repo::OrderBrowse { terms: &terms, view, limit: BULK_MAX, ..Default::default() },
        )
        .await;
        for o in found {
            if kind == Kind::Invoice && o.is_cancelled() {
                continue;
            }
            if kind == Kind::PackingSlip
                && !repo::order_items(&state.db, &o.id).await.iter().any(|i| i.requires_shipping != 0)
            {
                continue;
            }
            orders.push(o);
        }
    } else {
        for id in ids {
            if let Some(o) = repo::find_order(&state.db, id).await {
                orders.push(o);
            }
        }
    }
    if orders.is_empty() {
        return flash_to("/vuuut/ecom/orders/", "error", "No orders to print.");
    }
    // Oldest first: the order they were placed, which is how a stack of
    // slips is packed and how invoice numbers are given.
    orders.sort_by(|a, b| a.number.cmp(&b.number));
    let bytes = pdf::build(&state, kind, &orders, &actor_name(&actor)).await;
    let name = if orders.len() == 1 {
        let inv = repo::invoice_for(&state.db, &orders[0].id).await;
        pdf::download_name(kind, &orders[0], inv.as_ref())
    } else {
        format!("{}s-{}-to-{}.pdf", kind.slug(), orders[0].number, orders[orders.len() - 1].number)
    };
    pdf::response(bytes, &name, true)
}

// ---------------------------------------------------------------------------
// settings
// ---------------------------------------------------------------------------

fn switch(name: &str, on: bool) -> String {
    format!(
        r#"<label class="switch"><input type="checkbox" name="{name}" value="1"{c}><span class="track"><span class="thumb"></span></span></label>"#,
        c = if on { " checked" } else { "" }
    )
}

fn row(icon: &str, tint: &str, title: &str, detail: &str, control: &str) -> String {
    format!(
        r#"<div class="ec-setting"><span class="ic tint-{tint}">{ic}</span>
<div class="ec-setting-text"><b>{title}</b>{detail_html}</div>
<div class="ec-setting-control">{control}</div></div>"#,
        detail_html = if detail.is_empty() { String::new() } else { format!("<span>{detail}</span>") },
        ic = svg(icon),
        title = esc(title),
    )
}

async fn next_seq(state: &AppState, s: &DocSettings) -> (i64, i64) {
    let (count, max) = repo::invoice_counter(&state.db).await;
    (count, max.map(|m| m + 1).unwrap_or(s.start).max(s.start))
}

pub(crate) async fn documents_page(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    let actor = match guard(&state, &headers, Role::Administrator, false).await {
        Ok(a) => a,
        Err(r) => return r,
    };
    let s = pdf::doc_settings(&state);
    let site_title = state.settings.get_str("title").unwrap_or_default();
    let store_name = store_settings(&state).name(&site_title).to_string();
    let (issued, next) = next_seq(&state, &s).await;
    let today = vuuut_core::dates::now_db();
    let next_number = docs::invoice_number(next, &s.prefix, &s.suffix, s.padding, &today);
    let numbering_note = if issued == 0 {
        format!("No invoices yet. The first will be <b>{}</b>.", esc(&next_number))
    } else {
        format!(
            "{} issued so far. The next will be <b>{}</b>. Numbers already given never change, and the start can only move the next number up.",
            countable(issued, "invoice"),
            esc(&next_number)
        )
    };
    let logo_url = if s.logo.is_empty() { String::new() } else { vuuut_core::url::base(&s.logo) };
    let paper = |k: &str, l: &str| {
        format!(r#"<option value="{k}"{sel}>{l}</option>"#, sel = if s.paper.key() == k { " selected" } else { "" })
    };
    let latest =
        repo::browse_orders(&state.db, &repo::OrderBrowse { view: "all", limit: 1, ..Default::default() }).await.0;
    let preview = if latest.is_empty() {
        r#"<p class="muted ec-hint">Previews use your latest order, so they appear once there is one.</p>"#.to_string()
    } else {
        format!(
            r#"<div class="ec-doc-preview"><a class="btn tonal" href="{DOCS}preview.pdf?kind=invoice" target="_blank" rel="noopener">{f} Preview invoice</a><a class="btn tonal" href="{DOCS}preview.pdf?kind=packing-slip" target="_blank" rel="noopener">{f} Preview packing slip</a><span class="muted">Uses order #{n} and the settings as saved. Previews never give out an invoice number.</span></div>"#,
            f = svg("file"),
            n = latest[0].number,
        )
    };
    let body = format!(
        r#"<form id="ec-docs" method="post" action="{DOCS}">
<div class="section">Letterhead</div>
<div class="card padded ec-set rise" style="--i:2">
<div class="ec-doc-logo" data-logo>
<div class="ec-doc-logo-box">{logo_img}</div>
<div class="ec-doc-logo-text"><b>Logo</b><span class="muted">A PNG, JPEG or WebP from your media library. Without one, the business name is printed instead.</span>
<div class="ec-doc-logo-btns"><button class="btn tonal small" type="button" data-logo-pick>{lib} Choose from media</button><button class="btn text small" type="button" data-logo-clear{clear_hidden}>Remove</button></div></div>
<input type="hidden" name="ecom_doc_logo" value="{logo}"></div>
<div class="ec-grid2 ec-set-fields">
<label class="field"><input name="ecom_doc_company" value="{company}" placeholder=" " maxlength="120"><span>Business name (blank uses “{store}”)</span></label>
<label class="field"><input name="ecom_doc_accent" value="{accent}" type="color" placeholder=" "><span>Accent colour</span></label>
</div>
<div class="ec-grid2 ec-set-fields">
<label class="field"><textarea name="ecom_doc_address" rows="4" placeholder=" " maxlength="1000">{address}</textarea><span>Business address</span></label>
<label class="field"><textarea name="ecom_doc_contact" rows="4" placeholder=" " maxlength="500">{contact}</textarea><span>Email, phone, website — one per line</span></label>
</div>
<div class="ec-grid2 ec-set-fields">
<label class="field"><input name="ecom_doc_tax_label" value="{tax_label}" placeholder=" " maxlength="40"><span>Tax number label (VAT number, GSTIN, BIN, ABN…)</span></label>
<label class="field"><input name="ecom_doc_tax_id" value="{tax_id}" placeholder=" " maxlength="60"><span>Tax number</span></label>
</div>
<div class="ec-set-fields"><label class="field"><textarea name="ecom_doc_footer" rows="2" placeholder=" " maxlength="800">{footer}</textarea><span>Small print at the foot of every page</span></label></div>
</div>

<div class="section">Invoice numbers</div>
<div class="card padded ec-set rise" style="--i:3">
<div class="ec-grid4 ec-set-fields">
<label class="field"><input name="ecom_doc_prefix" value="{prefix}" placeholder=" " maxlength="20"><span>Prefix</span></label>
<label class="field"><input name="ecom_doc_suffix" value="{suffix}" placeholder=" " maxlength="20"><span>Suffix</span></label>
<label class="field"><input name="ecom_doc_padding" value="{padding}" type="number" min="0" max="{max_pad}" step="1" placeholder=" "><span>Digits</span></label>
<label class="field"><input name="ecom_doc_start" value="{start}" type="number" min="1" max="{max_start}" step="1" placeholder=" "><span>Start at</span></label>
</div>
<p class="muted ec-hint">Invoices have their own numbers, one after another with no gaps, apart from order numbers. Use <code>{{year}}</code>, <code>{{month}}</code> or <code>{{day}}</code> in the prefix or suffix for the date the invoice is issued. {numbering_note}</p>
</div>

<div class="section">Documents</div>
<div class="card padded ec-set rise" style="--i:4">
<div class="ec-grid2 ec-set-fields"><label class="field fixed"><select name="ecom_doc_paper">{a4}{letter}</select><span>Paper</span>{caret}</label><div></div></div>
{sku}{slip_prices}
</div>

<div class="section">Customers</div>
<div class="card padded ec-set rise" style="--i:5">
{attach}{customer}
</div>
<div class="ec-actions"><button class="btn" type="submit">{check} Save</button></div>
</form>
<div class="section">Preview</div>
<div class="card padded rise" style="--i:6">{preview}</div>
<script>
(function () {{
  var box = document.querySelector('[data-logo]');
  if (!box) return;
  var input = box.querySelector('input[name=ecom_doc_logo]');
  var img = box.querySelector('.ec-doc-logo-box');
  var clear = box.querySelector('[data-logo-clear]');
  function set(url) {{
    var i = url.indexOf('/content/images/');
    input.value = i >= 0 ? url.slice(i) : '';
    img.innerHTML = '';
    if (input.value) {{ var el = document.createElement('img'); el.src = url; el.alt = ''; img.appendChild(el); }}
    else {{ img.textContent = 'No logo'; }}
    clear.hidden = !input.value;
  }}
  box.querySelector('[data-logo-pick]').addEventListener('click', function () {{
    if (!window.VuuutMedia) return;
    window.VuuutMedia.open({{ type: 'image', onSelect: function (url) {{
      if (!/\.(png|jpe?g|webp)(\?|$)/i.test(url) || url.indexOf('/content/images/') < 0) {{ alert('Choose a PNG, JPEG or WebP image from your media library.'); return; }}
      set(url);
    }} }});
  }});
  clear.addEventListener('click', function () {{ set(''); }});
}})();
</script>
<script src="{ASSETS}/media-picker.js?v={mp}" defer></script>"#,
        logo_img = if logo_url.is_empty() {
            "No logo".to_string()
        } else {
            format!(r#"<img src="{}" alt="">"#, esc(&logo_url))
        },
        clear_hidden = if s.logo.is_empty() { " hidden" } else { "" },
        lib = svg("library"),
        logo = esc(&s.logo),
        company = esc(&s.company),
        store = esc(&store_name),
        accent = esc(&s.accent),
        address = esc(&s.address),
        contact = esc(&s.contact),
        tax_label = esc(&s.tax_label),
        tax_id = esc(&s.tax_id),
        footer = esc(&s.footer),
        prefix = esc(&s.prefix),
        suffix = esc(&s.suffix),
        padding = s.padding,
        max_pad = docs::MAX_PADDING,
        start = s.start,
        max_start = docs::MAX_START,
        a4 = paper("a4", "A4 (210 × 297 mm)"),
        letter = paper("letter", "US Letter (8.5 × 11 in)"),
        caret = crate::SELECT_CARET,
        sku = row(
            "box",
            "blue",
            "Show SKUs",
            "Under each item's name on invoices and packing slips.",
            &switch("ecom_doc_show_sku", s.show_sku)
        ),
        slip_prices = row(
            "receipt",
            "amber",
            "Prices on packing slips",
            "Off by default: a slip travels in the parcel, which may be a gift.",
            &switch("ecom_doc_slip_prices", s.slip_prices)
        ),
        attach = row(
            "mail",
            "pink",
            "Attach the invoice to the order email",
            "Sent with the receipt (when receipts are on in Store settings). Gives the order its invoice number.",
            &switch("ecom_doc_attach", s.attach)
        ),
        customer = row(
            "person",
            "teal",
            "Let buyers download their invoice",
            "A “Download invoice” link on the buyer's order page once the order is paid.",
            &switch("ecom_doc_customer", s.customer)
        ),
        check = svg("check"),
        mp = crate::asset_hash(include_str!("../../assets/media-picker.js")),
    );
    ecom_page(&actor, "Invoices & packing slips", "settings", &q, "", Some("/vuuut/ecom/settings/"), &body)
}

pub(crate) async fn documents_save(
    State(state): State<AppState>,
    headers: HeaderMap,
    Form(pairs): Form<Vec<(String, String)>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, true).await {
        return r;
    }
    let form: HashMap<String, String> = pairs.into_iter().collect();
    let get = |k: &str| form.get(k).cloned().unwrap_or_default();
    let on = |k: &str| form.get(k).is_some_and(|v| v == "1");
    let num = |k: &str| get(k).trim().parse::<i64>().ok();
    let Some(padding) = num(docs::KEY_PADDING).filter(|n| (0..=docs::MAX_PADDING as i64).contains(n)) else {
        return flash_to(DOCS, "error", &format!("Digits is a whole number from 0 to {}.", docs::MAX_PADDING));
    };
    let Some(start) = num(docs::KEY_START).filter(|n| (1..=docs::MAX_START).contains(n)) else {
        return flash_to(DOCS, "error", "Start at is a whole number from 1.");
    };
    let Some(accent) = docs::clean_hex(&get(docs::KEY_ACCENT)) else {
        return flash_to(DOCS, "error", "Choose an accent colour.");
    };
    // The picker hands back a full address, or one under the site's
    // subdirectory; only the `/content/images/…` part is stored.
    let raw_logo = get(docs::KEY_LOGO);
    let logo = docs::clean_logo(raw_logo.find("/content/images/").map(|i| &raw_logo[i..]).unwrap_or(&raw_logo));
    if !raw_logo.trim().is_empty() && logo.is_empty() {
        return flash_to(DOCS, "error", "The logo has to be a PNG, JPEG or WebP from your media library.");
    }
    // Read back through the rules, so what is stored is what is used.
    let read = DocSettings::read(|k| match k {
        k if k == docs::KEY_LOGO => Some(logo.clone()),
        k if k == docs::KEY_ACCENT => Some(accent.clone()),
        k if [docs::KEY_SHOW_SKU, docs::KEY_SLIP_PRICES, docs::KEY_ATTACH, docs::KEY_CUSTOMER].contains(&k) => {
            Some(on(k).to_string())
        }
        k => Some(get(k)),
    });
    let writes = [
        (docs::KEY_COMPANY, serde_json::json!(read.company)),
        (docs::KEY_ADDRESS, serde_json::json!(read.address)),
        (docs::KEY_TAX_LABEL, serde_json::json!(read.tax_label)),
        (docs::KEY_TAX_ID, serde_json::json!(read.tax_id)),
        (docs::KEY_CONTACT, serde_json::json!(read.contact)),
        (docs::KEY_LOGO, serde_json::json!(read.logo)),
        (docs::KEY_FOOTER, serde_json::json!(read.footer)),
        (docs::KEY_PREFIX, serde_json::json!(read.prefix)),
        (docs::KEY_SUFFIX, serde_json::json!(read.suffix)),
        (docs::KEY_PADDING, serde_json::json!(padding.to_string())),
        (docs::KEY_START, serde_json::json!(start.to_string())),
        (docs::KEY_PAPER, serde_json::json!(read.paper.key())),
        (docs::KEY_ACCENT, serde_json::json!(read.accent)),
        (docs::KEY_SHOW_SKU, serde_json::json!(read.show_sku)),
        (docs::KEY_SLIP_PRICES, serde_json::json!(read.slip_prices)),
        (docs::KEY_ATTACH, serde_json::json!(read.attach)),
        (docs::KEY_CUSTOMER, serde_json::json!(read.customer)),
    ];
    for (key, value) in writes {
        if let Err(e) = state.settings.set(&state.db, key, &value).await {
            tracing::error!("ecom: saving {key} failed: {}", e.message());
            return flash_to(DOCS, "error", "Saving failed — check the logs.");
        }
    }
    crate::tools::tool_saved(&state, DOCS, "Invoice and packing slip settings saved.")
}

/// The latest order drawn with the saved settings. An invoice preview shows
/// the order's real number if it has one, or the next number, marked as a
/// preview — and gives nothing out.
pub(crate) async fn documents_preview(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<HashMap<String, String>>,
) -> Response {
    if let Err(r) = guard(&state, &headers, Role::Administrator, false).await {
        return r;
    }
    let Some(kind) = q.get("kind").and_then(|k| kind_of(k)) else {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    };
    let Some(o) = repo::browse_orders(&state.db, &repo::OrderBrowse { view: "all", limit: 1, ..Default::default() })
        .await
        .0
        .into_iter()
        .next()
    else {
        return flash_to(DOCS, "error", "There are no orders to preview yet.");
    };
    let s = pdf::doc_settings(&state);
    let items = repo::order_items(&state.db, &o.id).await;
    let invoice = match repo::invoice_for(&state.db, &o.id).await {
        Some(i) => i,
        None => {
            let (_, next) = next_seq(&state, &s).await;
            let now = vuuut_core::dates::now_db();
            repo::Invoice {
                order_id: o.id.clone(),
                seq: next,
                number: format!("{} (preview)", docs::invoice_number(next, &s.prefix, &s.suffix, s.padding, &now)),
                issued_at: now,
            }
        }
    };
    let seller = pdf::seller(&state, &s);
    let logo = pdf::site_logo(&state, &s);
    let doc = pdf::DocOrder { order: &o, items: &items, invoice: (kind == Kind::Invoice).then_some(&invoice) };
    let bytes = pdf::render(kind, &s, &seller, logo.as_ref(), &[doc]);
    pdf::response(bytes, &format!("{}-preview.pdf", kind.slug()), true)
}
