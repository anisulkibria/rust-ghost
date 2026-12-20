//! The one "When" panel: starts / ends, all day, time zone, and how it
//! repeats (every N days / weeks on chosen weekdays / months / the nth
//! weekday / years; no end, until a day or N times; days to skip).
//!
//! An event in the Events app and a date in Calendars & Schedules are
//! scheduled with this same panel and the same field names, read by
//! `vuuut_core::events::EventInput` and `vuuut_core::calendars::EntryInput`,
//! and expanded by the same rules. Change it here and both change.
//!
//! [`SCRIPT`] shows only what applies (repeat options for a repeat, weekdays
//! for weekly, no times for all day) and keeps the end day on the start day
//! until it is changed by hand. Without it every field shows and the form
//! still saves.

use crate::{esc, SELECT_CARET};
use chrono::{Datelike, NaiveDate};
use vuuut_core::events::{Freq, Recurrence, WEEKDAYS};

pub(crate) struct When<'a> {
    pub start_date: NaiveDate,
    /// `HH:MM`, or empty for all day.
    pub start_time: String,
    /// The last day (inclusive, as people say it).
    pub end_date: NaiveDate,
    pub end_time: String,
    pub all_day: bool,
    /// The item's own zone; empty for the default.
    pub timezone: &'a str,
    /// The default zone's name, for "Default (Europe/London)".
    pub default_zone: &'a str,
    pub rule: Option<Recurrence>,
    pub exdates: &'a [NaiveDate],
    /// Extra lines under the repeat options (an event's next sessions).
    pub preview: String,
    /// What a repeat means here.
    pub hint: &'a str,
}

fn select(name: &str, label: &str, opts: &[(String, String)], current: &str) -> String {
    let o: String = opts
        .iter()
        .map(|(v, l)| {
            format!(
                r#"<option value="{v}"{s}>{l}</option>"#,
                v = esc(v),
                s = if v == current { " selected" } else { "" },
                l = esc(l)
            )
        })
        .collect();
    format!(
        r#"<label class="field fixed"><select name="{name}">{o}</select><span>{l}</span>{SELECT_CARET}</label>"#,
        l = esc(label)
    )
}

pub(crate) fn fields(w: &When) -> String {
    let zones: Vec<(String, String)> =
        std::iter::once((String::new(), format!("Default ({})", w.default_zone.replace('_', " "))))
            .chain(chrono_tz::TZ_VARIANTS.iter().map(|z| (z.name().to_string(), z.name().replace('_', " "))))
            .collect();
    let rec = w.rule.clone().unwrap_or_default();
    let freq = if rec.freq.is_empty() { "none".to_string() } else { rec.freq.clone() };
    let days: String = WEEKDAYS
        .iter()
        .enumerate()
        .map(|(i, d)| {
            format!(
                r#"<label class="ev-day"><input type="checkbox" name="repeat_days" value="{i}"{c}><span>{d}</span></label>"#,
                c = if rec.days.contains(&(i as u8)) || (rec.days.is_empty() && w.start_date.weekday().num_days_from_monday() as usize == i) { " checked" } else { "" },
            )
        })
        .collect();
    let repeat_end = if rec.until.is_some() {
        "until"
    } else if rec.count > 0 {
        "count"
    } else {
        "never"
    };
    let exdates = w.exdates.iter().map(|d| d.format("%Y-%m-%d").to_string()).collect::<Vec<_>>().join("\n");
    let freqs: Vec<(String, String)> = Freq::ALL.iter().map(|f| (f.key().to_string(), f.label().to_string())).collect();
    format!(
        r#"<div class="ev-when-block" data-when><div class="ev-when-grid"><label class="field fixed"><input type="date" name="start_date" value="{sd}" required><span>Starts</span></label>
<label class="field fixed ev-time"><input type="time" name="start_time" value="{stt}"><span>Time</span></label>
<label class="field fixed"><input type="date" name="end_date" value="{ed}"><span>Ends</span></label>
<label class="field fixed ev-time"><input type="time" name="end_time" value="{ett}"><span>Time</span></label></div>
<div class="ev-inline"><label class="ec-check"><input type="checkbox" name="all_day" value="1"{allday}> All day</label>{tzsel}</div>
<div class="ev-repeat" data-repeat="{freq}">{freqsel}
<div class="ev-rep-more"><label class="field fixed" style="max-width:150px"><input type="number" name="repeat_interval" min="1" max="99" value="{interval}"><span>Every … (interval)</span></label>
<div class="ev-days" data-weekly>{days}</div>
<div class="ev-ends"><label class="ec-check"><input type="radio" name="repeat_end" value="never"{e_never}> No end</label>
<label class="ec-check"><input type="radio" name="repeat_end" value="until"{e_until}> Until <input type="date" name="repeat_until" value="{until}" class="ec-in ev-mini"></label>
<label class="ec-check"><input type="radio" name="repeat_end" value="count"{e_count}> After <input type="number" name="repeat_count" min="1" max="500" value="{count}" class="ec-in ev-mini"> times</label></div>
<label class="field"><textarea name="exdates" rows="2" placeholder=" ">{exdates}</textarea><span>Skip these dates (YYYY-MM-DD, one per line)</span></label>{preview}</div></div>
<p class="muted ec-hint">{hint}</p></div>"#,
        sd = w.start_date.format("%Y-%m-%d"),
        stt = if w.all_day { "" } else { w.start_time.as_str() },
        ed = w.end_date.format("%Y-%m-%d"),
        ett = if w.all_day { "" } else { w.end_time.as_str() },
        allday = if w.all_day { " checked" } else { "" },
        tzsel = select("timezone", "Time zone", &zones, w.timezone),
        freqsel = select("repeat", "Repeats", &freqs, &freq),
        interval = rec.interval.max(1),
        e_never = if repeat_end == "never" { " checked" } else { "" },
        e_until = if repeat_end == "until" { " checked" } else { "" },
        e_count = if repeat_end == "count" { " checked" } else { "" },
        until = rec.until.map(|u| u.format("%Y-%m-%d").to_string()).unwrap_or_default(),
        count = if rec.count > 0 { rec.count.to_string() } else { "10".into() },
        exdates = esc(&exdates),
        preview = w.preview,
        hint = esc(w.hint),
    )
}

/// For a page that has the panel without the Events editor's own script.
pub(crate) const SCRIPT: &str = r#"<script>(()=>{document.querySelectorAll('[data-when]').forEach(b=>{const v=n=>{const e=b.querySelector('[name="'+n+'"]');return e?e.value:''};const show=(s,on)=>b.querySelectorAll(s).forEach(e=>{e.hidden=!on});
const sync=()=>{const f=v('repeat');show('.ev-rep-more',f&&f!=='none');show('[data-weekly]',f==='weekly');const ad=b.querySelector('[name=all_day]');b.querySelectorAll('.ev-time').forEach(e=>{e.hidden=!!(ad&&ad.checked)})};
b.addEventListener('change',sync);sync();const sd=b.querySelector('[name=start_date]'),ed=b.querySelector('[name=end_date]');if(sd&&ed){let follow=!ed.value||ed.value===sd.value;ed.addEventListener('input',()=>{follow=false});sd.addEventListener('change',()=>{if(follow)ed.value=sd.value;ed.min=sd.value})}})})();</script>"#;
