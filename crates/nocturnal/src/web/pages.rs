//! The pages. Maud templates over `SiteData`: what the JavaScript site drew
//! from `site.json`, now rendered by the bot from the typed snapshot. The
//! visual design is the same stylesheet; charts are placeholders the Perses
//! island fills.

use maud::{html, Markup, PreEscaped, DOCTYPE};

use crate::profiles::Profile;
use crate::site::{ItemView, RaidView, SiteData};

pub(crate) const CSS: &str = include_str!("site.css");

/// The site's two faces: Cormorant for the brand, Atkinson for everything else.
pub(crate) const FONTS: &str = "https://fonts.googleapis.com/css2?family=Cormorant+Garamond:wght@500;600&family=Atkinson+Hyperlegible:ital,wght@0,400;0,700;1,400&display=swap";

/// Tooltips, the item dialog, the roster filter and sign-out: the little
/// behaviour every page shares, in one place, with no data of its own.
pub(crate) const PAGE_JS: &str = r#"
const tip=document.createElement('div');tip.id='tip';tip.hidden=true;document.body.appendChild(tip);
function placeTip(x,y){const w=tip.offsetWidth,h=tip.offsetHeight;tip.style.left=Math.min(x+14,innerWidth-w-8)+'px';tip.style.top=(y+18+h>innerHeight?y-h-8:y+18)+'px';}
document.addEventListener('mouseover',e=>{const el=e.target.closest('[data-tip]');if(!el)return;tip.textContent=el.dataset.tip;tip.hidden=false;placeTip(e.clientX,e.clientY);});
document.addEventListener('mousemove',e=>{if(!tip.hidden)placeTip(e.clientX,e.clientY);});
document.addEventListener('mouseout',e=>{if(e.target.closest&&e.target.closest('[data-tip]'))tip.hidden=true;});
const rq=document.getElementById('rq');if(rq){rq.addEventListener('input',()=>{const q=rq.value.trim().toLowerCase();document.querySelectorAll('#rt tbody tr').forEach(tr=>{tr.hidden=!!q&&!tr.textContent.toLowerCase().includes(q);});document.querySelectorAll('.clscard').forEach(sec=>{const cm=!!q&&sec.querySelector('h2').textContent.toLowerCase().includes(q);let any=false;sec.querySelectorAll('tbody tr').forEach(tr=>{const hit=!q||cm||tr.textContent.toLowerCase().includes(q);tr.hidden=!hit;any=any||hit;});sec.hidden=!any;});});}
document.querySelectorAll('table.sortable').forEach(t=>{t.querySelectorAll('th[data-k]').forEach((th,i)=>{th.tabIndex=0;const go=()=>{const num=th.dataset.k==='n';const asc=th.getAttribute('aria-sort')==='descending'||(!th.hasAttribute('aria-sort')&&!num);t.querySelectorAll('th[aria-sort]').forEach(h=>h.removeAttribute('aria-sort'));th.setAttribute('aria-sort',asc?'ascending':'descending');const tb=t.tBodies[0];const v=tr=>tr.cells[i].dataset.v||'';[...tb.rows].sort((a,b)=>{const x=v(a),y=v(b);const c=num?(parseFloat(x)-parseFloat(y)):x.localeCompare(y,undefined,{sensitivity:'base'});return asc?c:-c;}).forEach(r=>tb.appendChild(r));};th.addEventListener('click',go);th.addEventListener('keydown',e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();go();}});});});
const vm=document.getElementById('v-members'),vc=document.getElementById('v-class');if(vm&&vc){const show=c=>{document.getElementById('view-members').hidden=c;document.getElementById('view-class').hidden=!c;vm.setAttribute('aria-pressed',String(!c));vc.setAttribute('aria-pressed',String(c));};vm.addEventListener('click',()=>{show(false);history.replaceState(null,'','#members');});vc.addEventListener('click',()=>{show(true);history.replaceState(null,'','#by-class');});if(location.hash==='#by-class')show(true);}
const so=document.getElementById('signout');if(so)so.addEventListener('click',async()=>{try{await fetch('/perses/api/auth/logout',{credentials:'include'});}catch(e){}location.href='/';});
fetch('/perses/api/v1/user/whoami').then(r=>r.ok?r.json():null).then(u=>{const w=document.getElementById('who');if(!w)return;const n=u&&u.metadata&&u.metadata.name;w.innerHTML=n?('signed in as <b>'+n.replace(/[&<>]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;'}[c]))+'</b> · <button class="namelink" id="signout">sign out</button>'):'not signed in';const so=document.getElementById('signout');if(so)so.addEventListener('click',async()=>{try{await fetch('/perses/api/auth/logout',{credentials:'include'});}catch(e){}location.href='/';});}).catch(()=>{});
"#;

/// The installed island's hash, read per render: the puller replaces the
/// island on every poll but restarts the bot only for a new binary, so a
/// version cached at boot would keep pages pointing at a bundle that is no
/// longer there (an island-only change would never reach a browser).
fn island_version() -> String {
    crate::web::ASSETS_DIR
        .get()
        .and_then(|d| d.parent().map(|p| p.join(".sha256")))
        .and_then(|f| std::fs::read_to_string(f).ok())
        .map(|s| s.trim().chars().take(12).collect())
        .filter(|s: &String| !s.is_empty())
        .unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_owned())
}

fn layout_full(title: &str, current: &str, body: Markup, island: bool, wide: bool) -> String {
    let v = island_version();
    let doc = html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) " · Nocturnal" }
                // A tab icon (kilowattfpv, feedback channel, 2026-09-02): a
                // crescent, inline so it needs no extra request or route.
                link rel="icon" href=(FAVICON);
                link rel="stylesheet" href=(FONTS);
                style { (PreEscaped(CSS)) }
                @if island { link rel="stylesheet" href={ "/assets/island.css?v=" (v) }; }
            }
            body {
                (site_nav(current))
                main id="main" class=[wide.then_some("wide")] { (body) }
                script { (PreEscaped(PAGE_JS)) }
                @if island { script type="module" src={ "/assets/island.js?v=" (v) } {} }
            }
        }
    };
    doc.into_string()
}

/// The bar across the top of every page, the spell tracker's included, so
/// moving between them feels like one site. `current` marks the tab.
pub(crate) fn site_nav(current: &str) -> Markup {
    let cur = |tab: &str| (current == tab).then_some("page");
    html! {
        nav class="site" { div class="in" {
            a class="brand" href="/" { "Nocturnal" }
            a class="tab" href="/" aria-current=[cur("raid")] { "Raid night" }
            a class="tab" href="/me" aria-current=[cur("me")] { "Me" }
            a class="tab" href="/roster" aria-current=[cur("roster")] { "Roster" }
            a class="tab" href="/loot" aria-current=[cur("loot")] { "Loot" }
            a class="tab" href="/kills" aria-current=[cur("kills")] { "Kills" }
            a class="tab" href="/flags" aria-current=[cur("flags")] title="Planes of Power flag progression" { "Flags" }
            a class="tab" href="/spells/" aria-current=[cur("spells")] title="Ziglax's spell turn-in tracker" { "Spells" }
            a class="tab" href="/perses/" title="The full Perses dashboards" { "Dashboards ↗" }
            span class="who" id="who" { "…" }
        } }
    }
}

/// Every page is wide now; prose constrains itself with .read.
pub(crate) fn layout(title: &str, current: &str, body: Markup, island: bool) -> String {
    layout_full(title, current, body, island, true)
}

// --- small helpers -------------------------------------------------------------------------

pub(crate) fn day(ms: i64) -> String {
    let (y, m, d) = civil(ms);
    const M: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let dow = [
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
    ][(ms.div_euclid(86_400_000)).rem_euclid(7) as usize];
    format!(
        "{dow} {d} {} {y}",
        M[(m as usize).saturating_sub(1).min(11)]
    )
}

fn hm(ms: i64) -> String {
    let s = ms.div_euclid(1000).rem_euclid(86_400);
    format!("{:02}:{:02}", s / 3600, (s % 3600) / 60)
}

fn civil(ms: i64) -> (i64, u32, u32) {
    let z = ms.div_euclid(86_400_000) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

fn ago(now: i64, ms: i64) -> String {
    if ms <= 0 {
        return "never".into();
    }
    let d = (now - ms).div_euclid(86_400_000);
    match d {
        i64::MIN..=0 => "today".into(),
        1 => "yesterday".into(),
        2..=13 => format!("{d} days ago"),
        14..=59 => format!("{} weeks ago", d / 7),
        60..=364 => format!("{} months ago", d / 30),
        _ => format!("{} years ago", d / 365),
    }
}

fn fmt(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 {
        format!("-{out}")
    } else {
        out
    }
}

fn enc(s: &str) -> String {
    urlencoding::encode(s).into_owned()
}

fn name_link(name: &str) -> Markup {
    html! { a class="namelink" href={ "/who/" (enc(name)) } { (name) } }
}

fn item_link(data: &SiteData, name: &str) -> Markup {
    let tip = data
        .items
        .get(name)
        .and_then(|i| i.data.clone())
        .unwrap_or_default();
    html! { a class="item" href={ "/item/" (enc(name)) } data-tip=[(!tip.is_empty()).then_some(tip)] { (name) } }
}

fn discord_box(what: &str) -> Markup {
    html! { div class="discord" { (what) " — that happens in Discord, not here. This site only looks." } }
}

/// A Perses panel placeholder for the island, which supplies the datasource
/// and the time range.
#[allow(clippy::too_many_arguments)]
fn panel(
    title: &str,
    kind: &str,
    query: &str,
    series_name: &str,
    start_ms: i64,
    end_ms: i64,
    height: u32,
    island: bool,
) -> Markup {
    // Each panel plugin validates its spec; an empty one is not "defaults".
    let spec = match kind {
        "BarChart" => serde_json::json!({
            "calculation": "last-number",
            "format": { "unit": "decimal", "shortValues": true },
            "sort": "desc",
            "mode": "value"
        }),
        "StatChart" => serde_json::json!({
            "calculation": "last-number",
            "format": { "unit": "decimal", "shortValues": true }
        }),
        _ => serde_json::json!({
            "legend": { "position": "right", "mode": "list" },
            "visual": { "lineWidth": 1.5, "areaOpacity": 0.05 }
        }),
    };
    let desc = serde_json::json!({
        "kind": kind, "title": title, "query": query, "seriesNameFormat": series_name,
        "start": start_ms, "end": end_ms, "height": height, "spec": spec,
    })
    .to_string();
    html! {
        section class="panel" {
            div class="ph" { b { (title) } span { "Perses · everquest" } }
            @if island {
                div class="pb" data-panel=(desc) style={ "min-height:" (height) "px" } { p class="empty" { "Loading from Perses…" } }
            } @else {
                div class="pb" { p class="empty" { "The Perses island is not installed on this server, so this chart cannot render." } }
            }
        }
    }
}

// --- pages ----------------------------------------------------------------------------------

pub fn not_ready() -> String {
    layout(
        "Warming up",
        "raid",
        html! {
            div class="read" { h1 { "Warming up" } p class="lede" { "The bot is replaying the ledger; the site renders the moment it is done. Reload in a few seconds." } }
        },
        false,
    )
}

/// The tab icon: a moon on the site's night ground, as a data URI.
pub(crate) const FAVICON: &str = "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 32 32'%3E%3Crect width='32' height='32' rx='7' fill='%230F1420'/%3E%3Cpath d='M20.5 5.5a10.5 10.5 0 1 0 6 18.3A9 9 0 0 1 20.5 5.5z' fill='%23D2A94B'/%3E%3C/svg%3E";

/// The drop zone's script: reveal it to the member the page is about, post
/// the dropped file as the request body, show the server's sentence.
const DROP_JS: &str = r#"(function(){var box=document.getElementById('drop');if(!box)return;var login=decodeURIComponent(location.pathname.split('/')[2]||'');fetch('/perses/api/v1/user/whoami').then(function(r){return r.ok?r.json():null}).then(function(u){var n=u&&u.metadata&&u.metadata.name;if(n&&n.toLowerCase()===login.toLowerCase()){box.hidden=false;}}).catch(function(){});var zone=document.getElementById('dropzone'),input=document.getElementById('dropfile'),note=document.getElementById('dropnote');function send(f){if(!f)return;if(f.size>524288){note.textContent=f.name+' is '+Math.round(f.size/1024)+' KB; an export is a few KB.';return;}note.textContent='Reading '+f.name+'…';fetch('/upload',{method:'POST',headers:{'x-filename':f.name,'content-type':'text/plain'},body:f}).then(function(r){return r.json()}).then(function(j){note.textContent=(j.ok?'✓ ':'✗ ')+j.message;if(j.ok){setTimeout(function(){location.reload();},4000);}}).catch(function(){note.textContent='The upload did not go through; try again, or /roster upload in Discord.';});}
['dragenter','dragover'].forEach(function(e){zone.addEventListener(e,function(ev){ev.preventDefault();zone.classList.add('over');});});['dragleave','drop'].forEach(function(e){zone.addEventListener(e,function(ev){ev.preventDefault();zone.classList.remove('over');});});zone.addEventListener('drop',function(ev){send(ev.dataTransfer.files[0]);});input.addEventListener('change',function(){send(input.files[0]);});})();"#;

pub fn me_redirect() -> String {
    layout(
        "Me",
        "me",
        html! {
            div class="read" { p class="lede" id="me-note" { "Finding you…" } }
            script { (PreEscaped(r#"fetch('/perses/api/v1/user/whoami').then(r=>r.ok?r.json():null).then(u=>{const n=u&&u.metadata&&u.metadata.name;if(n){location.replace('/member/'+encodeURIComponent(n));}else{document.getElementById('me-note').innerHTML='You are not signed in. <a href="/perses/api/auth/providers/oauth/discord/login?rd=%2Fme">Sign in with Discord</a>.';}}).catch(()=>{document.getElementById('me-note').textContent='Could not ask Perses who you are.';});"#)) }
        },
        false,
    )
}

pub fn raid(data: &SiteData, id: Option<&str>, island: bool) -> String {
    let Some(r) = (match id {
        Some(id) => data
            .raids
            .iter()
            .find(|r| r.id == id || r.aliases.iter().any(|a| a == id)),
        None => data.raids.first(),
    }) else {
        return layout(
            "Raid night",
            "raid",
            html! { div class="read" { h1 { "No raids yet" } p class="lede" { "The ledger holds no raid to show." } } },
            false,
        );
    };
    let is_last = data.raids.first().is_some_and(|f| f.id == r.id);
    let end = if r.exact {
        r.end_ms
    } else {
        r.end_ms + 900_000
    };
    let dps_total = r.loot.iter().map(|l| l.cost).sum::<i64>();
    let body = html! {
        div class="read" {
            div class="eyebrow" { (if is_last { "Last raid" } else { "Raid night" }) " · " (day(r.date_ms)) }
            h1 { (r.name) }
            p class="lede" {
                (hm(r.start_ms)) " to " (hm(r.end_ms))
                @if !r.exact { " " span class="mut" { "(last tick — this raid predates exact end times)" } }
                ". " b { (r.attendees.len()) " came" } ", " (r.ticks) " ticks at " (r.dkp_per_tick) " DKP, " b { (r.loot.len()) " drops" } " for " (fmt(dps_total)) " DKP."
            }
            div class="raidpick" {
                @for x in &data.raids {
                    a href={ "/raid/" (enc(&x.id)) } { button type="button" aria-pressed=(x.id == r.id) { (x.name) span class="mut" { " · " (day(x.date_ms).split(' ').skip(1).take(2).collect::<Vec<_>>().join(" ")) } } }
                }
            }
        }
        div class="panels" {
            (panel("Damage, by character", "BarChart",
                &format!("sort_desc(sum by (everquest_combat_source) (increase(everquest_combat_damage_total{{everquest_combat_direction=\"outgoing\",everquest_combat_source_type=\"player\"}}[{}s])))", ((end - r.start_ms) / 1000).max(60)),
                "{{everquest_combat_source}}", r.start_ms, end, 320, island))
            (panel("DPS through the night", "TimeSeriesChart",
                "sum by (everquest_combat_source) (rate(everquest_combat_damage_total{everquest_combat_direction=\"outgoing\",everquest_combat_source_type=\"player\"}[2m]))",
                "{{everquest_combat_source}}", r.start_ms, end, 320, island))
        }
        div class="read" {
            p class="mut" style="font-size:13px" { "Only characters running the DPS meter show up — set yours up with " code { "/dpstoken" } " in Discord." }
        }
        @if !r.kills.is_empty() {
            div class="read" {
                h2 { "What died" }
                p { @for (i, k) in r.kills.iter().enumerate() { @if i > 0 { " · " } b { (k.name) } " " span class="mut" { (hm(k.killed_ms)) @if k.evidence == "damage" { "~" } } } }
                p class="mut" style="font-size:13px" { "From the meters and the server's lockout notices; a time with ~ is when the boss last took damage, not the kill itself. Bosses only — the table officers keep." }
            }
        }
        div class="columns" {
            div class="col" {
                h2 { "What dropped" }
                @if r.loot.is_empty() { p class="empty" { "Nothing dropped — or nothing was bid on." } } @else {
                    div class="tablewrap" { table {
                        thead { tr { th { "Item" } th { "Went to" } th class="num" { "DKP" } th { "When" } } }
                        tbody { @for l in &r.loot { tr { td { (item_link(data, &l.item)) } td { (name_link(&l.winner)) } td class="num brassx" { (l.cost) } td class="mut" { (hm(l.ts_ms)) } } } }
                    } }
                }
            }
            div class="col" {
                @if is_last {
                    h2 { "Next raid" }
                    @if data.upcoming.is_empty() { p class="empty" { "Nothing scheduled in RaidHelper for the next two weeks." } } @else {
                        div class="next" { @for e in &data.upcoming { div class="ev" { span { b { (e.title) } small { (day(e.start_ms)) " · " (hm(e.start_ms)) } } span class="mut" { (e.signups) " signed up" } } } }
                    }
                }
                h2 { "Who came" }
                div class="chips" { @for a in &r.attendees { span class="chip" { (name_link(a)) } } }
            }
        }
        div class="read" {
            (discord_box("Want to bid, or start a raid?"))
        }
    };
    layout(&r.name, "raid", body, island)
}

fn characters_chips(data: &SiteData, chars: &[crate::site::CharacterView]) -> Markup {
    html! {
        div class="chips" { @for c in chars {
            @let key = c.name.to_lowercase();
            @let rank = match c.main { Some(nocturnal_core::MainRank::Main) => "M-", Some(nocturnal_core::MainRank::Second) => "M2-", None => "" };
            span class="chip" data-tip=[c.aa.map(|aa| format!("{aa} AA"))] {
                @if data.profiles.contains_key(&key) { a class="namelink" href={ "/char/" (enc(&c.name)) } { (c.name) " (" (rank) (c.level) ")" } }
                @else { (c.name) " (" (rank) (c.level) ")" }
                " " span class="mut" { (c.class) @if let Some(aa) = c.aa { " · " (aa) " AA" } }
                // The Quarmy page, when the roster has one (kilowattfpv, 2026-09-02).
                @if let Some(url) = c.profile_url.as_deref().filter(|u| u.starts_with("https://quarmy.com/")) {
                    " " a class="mut" href=(url) target="_blank" rel="noopener" title="Quarmy character page" { "↗ quarmy" }
                }
            }
        } }
    }
}

pub fn member(data: &SiteData, login: &str, island: bool) -> String {
    let Some(m) = data.members.get(login) else {
        return layout(
            "Me",
            "me",
            html! {
                div class="read" { h1 { "Not on the ledger" } p class="lede" { "Perses knows you as " b { (login) } ", but that name is not on the DKP ledger as someone raiding in the last 90 days." } (discord_box("Think that is wrong?")) }
            },
            false,
        );
    };
    let now = data.generated_ms;
    let body = html! {
            div class="read" {
                div class="eyebrow" { "You" }
                h1 { (m.name) @if m.discord != m.name { " " span class="mut" style="font:400 15px/1 'Atkinson Hyperlegible',system-ui,sans-serif" { "· " (m.discord) " on Discord" } } }
                div class="nums" {
                    div class="brass" { b { (fmt(m.dkp)) } span { "DKP" } }
                    div { b { (format!("{:.2}", m.attendance)) "%" } span { "attendance · best 8 of last 10 raid weeks" } }
                    div { b { (m.raids_attended) span style="font-size:16px;font-weight:400;color:var(--muted)" { " / " (data.raids.len()) } } span { "of the last " (data.raids.len()) " raids" } }
                }
    }
        div class="columns" {
            div class="col" {
                h2 { "Characters" }
                @if m.characters.is_empty() { p class="empty" { "Nothing on the roster yet — " code { "/roster add" } " in Discord, or run the meter and zone." } }
                @else { (characters_chips(data, &m.characters)) }
                @if m.characters.iter().any(|c| data.profiles.contains_key(&c.name.to_lowercase())) { p class="mut" style="font-size:13px" { "Underlined characters have a gear profile from the meter — click one." } }
                @else { p class="mut" style="font-size:13px" { "No gear profile yet: with the meter running, " code { "/magelo" } " in game sends one, and every zone-in after that keeps it current." } }
                // The drop zone (2026-09-08): a member on any Zeal build hands
                // the site a /outputfile export. Shown only to the member the
                // page is about; the server checks the login again on POST.
                div id="drop" class="drop" hidden {
                    h2 { "Or upload a Zeal export" }
                    p class="mut" style="font-size:13px" { "On any Zeal build: " code { "/outputfile quarmy" } " in game, then drop " code { "<Name>Quarmy.txt" } " here (it is in your EverQuest folder). Gear, level and AA are read; bags, bank and coin are dropped before anything is stored." }
                    label class="dropzone" id="dropzone" for="dropfile" { "Drop the file here, or click to choose" input type="file" id="dropfile" accept=".txt,text/plain" hidden; }
                    p id="dropnote" class="mut" style="font-size:13px" {}
                }
                script { (PreEscaped(DROP_JS)) }
            }
            div class="col" {
            div class="panels" {
                            (panel("Your damage, last 7 days", "TimeSeriesChart",
                    &format!("sum by (everquest_combat_source) (rate(everquest_combat_damage_total{{everquest_combat_direction=\"outgoing\",everquest_reporter=\"{}\"}}[5m]))", login.replace('"', "")),
                    "{{everquest_combat_source}}", now - 7 * 86_400_000, now, 300, island))
            }
                h2 { "Recent ledger" }
                @if m.history.is_empty() { p class="empty" { "Nothing yet." } } @else {
                    ul class="hist" { @for h in &m.history {
                        @let dkp = h["dkp"].as_i64().unwrap_or(0);
                        li {
                            span class={ "d " (if dkp < 0 { "neg" } else { "pos" }) } { (if dkp > 0 { "+" } else { "" }) (dkp) }
                            span {
                                @if h["kind"] == "raid" { (h["raid"].as_str().unwrap_or("Raid")) " " span class="mut" { "· " (h["ticks"].as_i64().unwrap_or(0)) " ticks" } }
                                @else if h["kind"] == "loot" { (item_link(data, h["item"].as_str().unwrap_or(""))) }
                                @else { (h["comment"].as_str().unwrap_or("")) }
                                small { @if h["kind"] != "raid" { @if let Some(rn) = h["raid"].as_str() { (rn) " · " } } (ago(now, h["ts_ms"].as_i64().unwrap_or(0))) }
                            }
                        }
                    } }
                }
            }
        }
        div class="read" {
            (discord_box("Need a meter token, or want to register a character?"))
        }
        };
    layout(&m.name, "me", body, island)
}

pub fn person(data: &SiteData, name: &str) -> String {
    let Some(p) = data.people.get(name) else {
        return layout(
            name,
            "roster",
            html! { div class="read" { h1 { (name) } p class="lede" { "Not on the roster." } } },
            false,
        );
    };
    let body = html! {
        div class="read" {
            div class="eyebrow" { "Member" }
            h1 { (name) @if let Some(d) = &p.discord { @if d != name { " " span class="mut" style="font:400 15px/1 'Atkinson Hyperlegible',system-ui,sans-serif" { "· " (d) " on Discord" } } } }
            h2 { "Characters" }
            @if p.characters.is_empty() { p class="empty" { "Nothing on the roster." } } @else { (characters_chips(data, &p.characters)) }
            (discord_box("Want to award or take DKP?"))
        }
    };
    layout(name, "roster", body, false)
}

/// The Quarm AA table, keyed by the client index the profile event carries
/// (altadv_vars.eqmacid): name, first-rank cost, per-rank increment, ranks.
/// Extracted from the published Quarm database; regenerate when the dump bumps.
#[derive(serde::Deserialize)]
struct AaRow {
    eqmacid: u16,
    name: String,
    cost: i64,
    cost_inc: i64,
    max_level: i64,
}

fn aa_table() -> &'static std::collections::HashMap<u16, AaRow> {
    static T: std::sync::OnceLock<std::collections::HashMap<u16, AaRow>> =
        std::sync::OnceLock::new();
    T.get_or_init(|| {
        serde_json::from_str::<Vec<AaRow>>(include_str!("aa_table.json"))
            .map(|rows| rows.into_iter().map(|r| (r.eqmacid, r)).collect())
            .unwrap_or_default()
    })
}

/// Points a trained ability has cost: rank r costs `cost + (r-1) * cost_inc`.
/// An index the table marks free (211: every Quarm character has it at rank
/// 3 without paying) costs nothing whatever the rank.
fn aa_points_spent(index: u16, rank: u8) -> i64 {
    let Some(row) = aa_table().get(&index) else {
        return 0;
    };
    (1..=i64::from(rank))
        .map(|r| row.cost + (r - 1) * row.cost_inc)
        .sum()
}

/// Points spent across a profile's trained abilities: what the roster's AA
/// column means, and what a member types into `/roster add`.
pub(crate) fn aa_points_total(abilities: &[(u16, u8)]) -> i64 {
    abilities.iter().map(|(i, r)| aa_points_spent(*i, *r)).sum()
}

const SLOT_ORDER: [&str; 22] = [
    "Charm",
    "Ear1",
    "Head",
    "Face",
    "Ear2",
    "Neck",
    "Shoulders",
    "Arms",
    "Back",
    "Wrist1",
    "Wrist2",
    "Range",
    "Hands",
    "Primary",
    "Secondary",
    "Ring1",
    "Ring2",
    "Chest",
    "Legs",
    "Feet",
    "Waist",
    "Ammo",
];
const CLASSES: [&str; 16] = [
    "",
    "Warrior",
    "Cleric",
    "Paladin",
    "Ranger",
    "Shadow Knight",
    "Druid",
    "Monk",
    "Bard",
    "Rogue",
    "Shaman",
    "Necromancer",
    "Wizard",
    "Magician",
    "Enchanter",
    "Beastlord",
];

/// The stat line an item shows in its cell: everything numeric, compact.
/// The stat cap the character sheet clamps to on Quarm (pre-PoP: 255 at
/// every level). Base + gear above it is headroom, not a number anyone sees.
const STAT_CAP: i64 = 255;

fn gear_stat_line(it: &crate::items::ItemSummary) -> String {
    let mut st: Vec<String> = Vec::new();
    for (n, v) in [("AC", it.ac), ("HP", it.hp), ("Mana", it.mana)] {
        if v != 0 {
            st.push(format!("{n} {v}"));
        }
    }
    for (n, v) in ["STR", "STA", "AGI", "DEX", "WIS", "INT", "CHA"]
        .iter()
        .zip(it.stats.iter())
    {
        if *v != 0 {
            st.push(format!("{n} {v:+}"));
        }
    }
    for (n, v) in ["MR", "FR", "CR", "DR", "PR"].iter().zip(it.resists.iter()) {
        if *v != 0 {
            st.push(format!("{n} {v:+}"));
        }
    }
    st.join(" · ")
}

fn gear_tip(it: &crate::items::ItemSummary) -> String {
    let mut parts: Vec<String> = Vec::new();
    if it.req_level > 0 {
        parts.push(format!("Req level {}", it.req_level));
    }
    let line = gear_stat_line(it);
    if !line.is_empty() {
        parts.push(line);
    }
    for (n, v) in [
        ("Click", &it.click),
        ("Focus", &it.focus),
        ("Worn", &it.worn),
        ("Proc", &it.proc_effect),
    ] {
        if let Some(v) = v {
            parts.push(format!("{n}: {v}"));
        }
    }
    parts.join("\n")
}

pub fn character(data: &SiteData, name: &str) -> String {
    let key = name.to_lowercase();
    let Some(p): Option<&Profile> = data.profiles.get(&key) else {
        return layout(
            name,
            "me",
            html! { div class="read" { h1 { "No profile" } p class="lede" { "Nothing has been reported for " b { (name) } ". With the meter running, " code { "/magelo" } " in game sends one." } } },
            false,
        );
    };
    let mut slots: Vec<&crate::profiles::Slot> = p.equipment.iter().collect();
    slots.sort_by_key(|s| SLOT_ORDER.iter().position(|x| *x == s.slot).unwrap_or(99));
    let gear_of = |id: i64| data.gear_items.get(&id.to_string());
    let (mut ac, mut hp, mut mana) = (0i64, 0i64, 0i64);
    let mut gstats = [0i64; 7];
    let mut gresists = [0i64; 5];
    for s in &slots {
        if let Some(it) = s.id.and_then(gear_of) {
            ac += it.ac;
            hp += it.hp;
            mana += it.mana;
            for (t, v) in gstats.iter_mut().zip(it.stats.iter()) {
                *t += v;
            }
            for (t, v) in gresists.iter_mut().zip(it.resists.iter()) {
                *t += v;
            }
        }
    }
    let class = CLASSES.get(p.class as usize).copied().unwrap_or("");
    let body = html! {
        div class="read" {
            div class="eyebrow" {
                @match p.source.as_deref() {
                    Some("quarmy_file") => { "Character · from a Quarmy export uploaded " (ago(data.generated_ms, p.reported_ms)) }
                    Some("inventory_file") => { "Character · from an inventory export uploaded " (ago(data.generated_ms, p.reported_ms)) }
                    _ => { "Character · reported " (ago(data.generated_ms, p.reported_ms)) }
                }
            }
            h1 { (p.name) " " span class="mut" style="font:400 16px/1 'Atkinson Hyperlegible',system-ui,sans-serif" { "· " (p.level) " " (class) @if !p.guild.is_empty() { " · " (p.guild) } } }
            // With a sheet (newer Zeal): the numbers the member sees in the
            // inventory window, item sums as detail. Without: item sums,
            // labelled as such - the game computes AC from item AC plus
            // defense and agility, HP from level, class, stamina and items,
            // and clamps every stat at its cap.
            @let sheet = |k: &str| p.sheet.get(k).copied();
            div class="stats" {
                @if let Some(v) = sheet("ac") { div { b { (fmt(v)) } span { "AC · " (fmt(ac)) " on gear" } } }
                @else { div { b { (fmt(ac)) } span { "AC on gear (item sum)" } } }
                @if let Some(v) = sheet("max_hp") { div { b { (fmt(v)) } span { "HP · " (fmt(hp)) " on gear" } } }
                @else { div { b { (fmt(hp)) } span { "HP on gear (item sum)" } } }
                @if let Some(v) = sheet("max_mana") { div { b { (fmt(v)) } span { "Mana · " (fmt(mana)) " on gear" } } }
                @else { div { b { (fmt(mana)) } span { "Mana on gear (item sum)" } } }
                @if let Some(v) = sheet("atk") { div { b { (fmt(v)) } span { "ATK" } } }
                @if p.aa_abilities.is_empty() {
                    div { b { (p.aa.get("spent").copied().unwrap_or(0)) } span { "AA ranks (update Zeal for points)" } }
                } @else {
                    div { b { (p.aa_abilities.iter().map(|(i, r)| aa_points_spent(*i, *r)).sum::<i64>()) } span { "AA points spent" } }
                }
                div { b { (p.aa.get("unspent").copied().unwrap_or(0)) } span { "AA unspent" } }
            }
            div class="stats" { @for (i, k) in ["str", "sta", "agi", "dex", "wis", "int", "cha"].iter().enumerate() {
                @let base = p.base_stats.get(*k).copied().unwrap_or(0);
                @let raw = base + gstats[i];
                @if let Some(v) = sheet(k) {
                    div { b { (v) } span { (k) " · base " (base) " + gear " (gstats[i]) @if raw > v { " (" (raw) " raw)" } } }
                } @else if base != 0 || gstats[i] != 0 {
                    // The sheet shows the capped value; the raw sum is the
                    // headroom a member actually cares about.
                    div { b { (raw.min(STAT_CAP)) } span { (k) " · base " (base) " + gear " (gstats[i]) @if raw > STAT_CAP { " (" (raw) ", over the " (STAT_CAP) " cap)" } } }
                }
            } }
            div class="stats" { @for (i, k) in ["MR", "FR", "CR", "DR", "PR"].iter().enumerate() {
                @if let Some(v) = sheet(&k.to_lowercase()) {
                    div { b { (v) } span { (k) " · " (gresists[i]) " on gear" } }
                } @else {
                    div { b { (gresists[i]) } span { (k) " on gear (race/class base not included)" } }
                }
            } }
        }
        div class="wide-block" {
            @if !p.aa_abilities.is_empty() {
                @let spent: i64 = p.aa_abilities.iter().map(|(i, r)| aa_points_spent(*i, *r)).sum();
                h2 { "Alternate Advancement" }
                p class="mut" style="font-size:14px" {
                    (p.aa_abilities.len()) " abilities · "
                    b { (spent) " points spent" }
                    " (" (p.aa.get("unspent").copied().unwrap_or(0)) " unspent)"
                }
                div class="chips" { @for (i, r) in &p.aa_abilities {
                    @let row = aa_table().get(i);
                    span class="chip" {
                        (row.map_or_else(|| format!("AA #{i}"), |x| x.name.clone()))
                        " " span class="mut" { (r) @if let Some(x) = row { "/" (x.max_level) } }
                    }
                } }
            }
            h2 { "Gear" }
            div class="gear" { @for s in &slots {
                @match s.id.and_then(gear_of) {
                    Some(it) => div class="g" { div class="s" { (s.slot) } div class="n" { span class="item" data-tip=(gear_tip(it)) { (it.name) } } },
                    None => @if let Some(n) = &s.name { div class="g" { div class="s" { (s.slot) } div class="n" { (n) } } } @else { div class="g empty" { div class="s" { (s.slot) } div class="n mut" { "—" } } },
                }
            } }
        }
        div class="read" {
            p class="mut" style="font-size:13px" { "Item numbers are the item's own; totals are gear only, not the character's computed stats — those come later." }
            (discord_box("Want this updated? Zone, or type /magelo in game."))
        }
    };
    layout(&p.name, "me", body, false)
}

pub fn roster(data: &SiteData) -> String {
    // Two views of the same people (2026-11-30). Until now the page was the
    // sheet's member x class matrix with DKP in a collapsed card under it;
    // officers found the grid hard to read and missed DKP and sorting there
    // (guild chat, 2026-11-30). So: a member list that carries DKP and
    // sorts on any column, and a plain list per class. Both are filtered by
    // the one search box; the view is remembered in the address (#by-class).
    let rows = roster_rows(data);
    let classes = nocturnal_core::CLASSES;
    let body = html! {
        div class="eyebrow" { "Who can we field" }
        h1 { "Roster" }
        p class="lede" { (rows.len()) " members, from the ledger. Click a column to sort; DKP and attendance are the same numbers as the bid buttons use." }
        // Profile coverage (2026-09-08): who the bid buttons and the upgrade
        // line can see, and who they cannot. A number to lean on, not an alarm.
        @if let Some(c) = &data.coverage {
            div class="card" {
                @let pct = (c.ratio() * 100.0).round() as i64;
                b { (c.current()) " of " (c.raiders) " raiders" } " have a character profile newer than " (c.fresh_days) " days ("
                span class=(if c.ratio() >= 0.8 { "good" } else { "warn" }) { (pct) "%" }
                ", target 80%): " (c.current_zeal) " from the meter, " (c.current_file) " from an upload."
                @if !c.stale.is_empty() {
                    details {
                        summary { "Without one: " (c.stale.len()) }
                        ul class="stale" { @for s in &c.stale {
                            li { (name_link(&s.name))
                                @if !s.characters.is_empty() { " " span class="mut" { "(" (s.characters.join(", ")) ")" } }
                                @if let Some(ms) = s.last_profile_ms { " " span class="mut" { "last profile " (ago(data.generated_ms, ms)) } }
                                @else { " " span class="mut" { "no profile yet" } }
                            }
                        } }
                        p class="mut" style="font-size:13px" { "To be counted: " code { "/magelo" } " in game with the meter running, or " code { "/outputfile quarmy" } " and " code { "/roster upload" } " the file (or drop it on your Me page)." }
                    }
                }
            }
        }
        div class="rosterbar" {
            div class="raidpick" role="group" aria-label="Roster view" {
                button type="button" id="v-members" aria-pressed="true" { "Members" }
                button type="button" id="v-class" aria-pressed="false" { "By class" }
            }
            input type="search" id="rq" placeholder="Filter by member, character or class" aria-label="Filter roster";
        }
        div id="view-members" {
            div class="tablewrap" { table id="rt" class="sortable" {
                thead { tr {
                    th data-k="t" { "Member" }
                    th data-k="t" { "Main" }
                    th data-k="t" { "Class" }
                    th data-k="n" class="num" aria-sort="descending" { "DKP" }
                    th data-k="n" class="num" title="Best 8 of the last 10 raid weeks" { "Attendance" }
                    th data-k="n" class="num" { "Raids" }
                    th data-k="n" { "Last active" }
                    th data-k="t" { "Other characters" }
                } }
                tbody { @for r in &rows { tr class=[(!r.raiding).then_some("idle")] {
                    td data-v=(r.name) { (name_link(&r.name)) }
                    @match r.main {
                        Some(c) => {
                            td data-v=(c.name) { (c.name) " " span class="mut" { (c.level) } }
                            td data-v=(c.class) { (c.class) }
                        }
                        None => { td data-v="" class="mut" { "—" } td data-v="" {} }
                    }
                    @match r.member {
                        Some(m) => {
                            td class="num brassx" data-v=(m.dkp) { (fmt(m.dkp)) }
                            td class="num" data-v=(format!("{:.1}", m.attendance)) { (format!("{:.1}", m.attendance)) "%" }
                            td class="num" data-v=(m.raids_attended) { (m.raids_attended) }
                            td class="mut" data-v=(m.last_active_ms) { @if m.last_active_ms > 0 { (ago(data.generated_ms, m.last_active_ms)) } }
                        }
                        None => { td class="num mut" data-v="-1e18" { "—" } td class="num" data-v="-1" {} td class="num" data-v="-1" {} td data-v="0" {} }
                    }
                    td class="alts" data-v=(r.others.len()) { @for (i, c) in r.others.iter().enumerate() {
                        @if i > 0 { ", " }
                        span title=(format!("{} {}", c.level, c.class)) { (c.name) } " " span class="mut" { (rank_tag(c)) (c.level) " " (short_class(&c.class)) }
                    } }
                } } }
            } }
        }
        div id="view-class" hidden {
            div class="bycls" { @for cls in classes {
                @let chars = class_list(&rows, cls);
                @if !chars.is_empty() {
                    @let mains = chars.iter().filter(|(c, _)| c.main == Some(nocturnal_core::MainRank::Main)).count();
                    @let seconds = chars.iter().filter(|(c, _)| c.main == Some(nocturnal_core::MainRank::Second)).count();
                    section class="clscard" {
                        h2 { (cls) " " span class="mut cnt" { (mains) " main" @if mains != 1 { "s" } " · " (seconds) " M2 · " (chars.len() - mains - seconds) " other" } }
                        table { tbody { @for (c, r) in &chars { tr class=[(!r.raiding).then_some("idle")] {
                            td class=[(c.main == Some(nocturnal_core::MainRank::Main)).then_some("m")] { (c.name) }
                            td class="num mut" { (rank_tag(c)) (c.level) }
                            td { (name_link(&r.name)) }
                            td class="num brassx" { @if let Some(m) = r.member { (fmt(m.dkp)) } }
                        } } } }
                    }
                }
            } }
        }
        p class="mut" style="font-size:13px" { "Greyed rows have not raided recently. M = main, M2 = second main." }
        (discord_box("Add or change a character?"))
    };
    layout_full("Roster", "roster", body, false, true)
}

/// One member on the roster page: their characters split into the main (or
/// the highest level, when none is marked) and the rest, and their DKP row
/// when they have one.
struct RosterRow<'a> {
    name: String,
    raiding: bool,
    main: Option<&'a crate::site::CharacterView>,
    others: Vec<&'a crate::site::CharacterView>,
    all: Vec<&'a crate::site::CharacterView>,
    member: Option<&'a crate::site::MemberView>,
}

/// Everyone on the roster or raiding, highest DKP first, ties by name so the
/// order never shuffles between renders. The page's sort starts from here.
fn roster_rows(data: &SiteData) -> Vec<RosterRow<'_>> {
    let by_name: std::collections::HashMap<&str, &crate::site::MemberView> = data
        .members
        .values()
        .map(|m| (m.name.as_str(), m))
        .collect();
    let row = |name: &str, raiding: bool, chars| {
        roster_row(name, raiding, chars, by_name.get(name).copied())
    };
    let mut rows: Vec<RosterRow<'_>> = data
        .people
        .iter()
        .map(|(name, p)| row(name, p.raiding, &p.characters))
        .collect();
    // Members are raiders, and raiders are people, so this adds no one on a
    // real render; it keeps a balance from vanishing if the two ever differ.
    for m in data.members.values() {
        if !data.people.contains_key(&m.name) {
            rows.push(row(&m.name, true, &m.characters));
        }
    }
    let dkp = |r: &RosterRow<'_>| r.member.map_or(i64::MIN, |m| m.dkp);
    rows.sort_by(|a, b| dkp(b).cmp(&dkp(a)).then_with(|| a.name.cmp(&b.name)));
    rows
}

fn roster_row<'a>(
    name: &str,
    raiding: bool,
    chars: &'a [crate::site::CharacterView],
    member: Option<&'a crate::site::MemberView>,
) -> RosterRow<'a> {
    let mut all: Vec<&crate::site::CharacterView> = chars.iter().collect();
    all.sort_by(|a, b| {
        main_rank(a)
            .cmp(&main_rank(b))
            .then(b.level.cmp(&a.level))
            .then_with(|| a.name.cmp(&b.name))
    });
    RosterRow {
        name: name.to_owned(),
        raiding,
        main: all.first().copied(),
        others: all.iter().skip(1).copied().collect(),
        all,
        member,
    }
}

/// Mains first, then second mains, then everything else.
fn main_rank(c: &crate::site::CharacterView) -> u8 {
    match c.main {
        Some(nocturnal_core::MainRank::Main) => 0,
        Some(nocturnal_core::MainRank::Second) => 1,
        None => 2,
    }
}

/// A class's characters for the by-class view: mains, then second mains, then
/// the rest; higher level first within each.
fn class_list<'a>(
    rows: &'a [RosterRow<'a>],
    class: &str,
) -> Vec<(&'a crate::site::CharacterView, &'a RosterRow<'a>)> {
    let mut out: Vec<_> = rows
        .iter()
        .flat_map(|r| {
            r.all
                .iter()
                .filter(|c| c.class == class)
                .map(move |c| (*c, r))
        })
        .collect();
    out.sort_by(|(a, ra), (b, rb)| {
        main_rank(a)
            .cmp(&main_rank(b))
            .then(rb.raiding.cmp(&ra.raiding))
            .then(b.level.cmp(&a.level))
            .then_with(|| a.name.cmp(&b.name))
    });
    out
}

fn rank_tag(c: &crate::site::CharacterView) -> &'static str {
    match c.main {
        Some(nocturnal_core::MainRank::Main) => "M-",
        Some(nocturnal_core::MainRank::Second) => "M2-",
        None => "",
    }
}

/// The three-letter class names the game and the raid window use.
fn short_class(class: &str) -> &str {
    match class {
        "Bard" => "BRD",
        "Beastlord" => "BST",
        "Cleric" => "CLR",
        "Druid" => "DRU",
        "Enchanter" => "ENC",
        "Magician" => "MAG",
        "Monk" => "MNK",
        "Necromancer" => "NEC",
        "Paladin" => "PAL",
        "Ranger" => "RNG",
        "Rogue" => "ROG",
        "Shadow Knight" | "Shadowknight" => "SHD",
        "Shaman" => "SHM",
        "Warrior" => "WAR",
        "Wizard" => "WIZ",
        other => other,
    }
}

pub fn loot(data: &SiteData) -> String {
    let mut all: Vec<(&RaidView, &crate::site::LootView)> = data
        .raids
        .iter()
        .flat_map(|r| r.loot.iter().map(move |l| (r, l)))
        .collect();
    all.sort_by_key(|(_, l)| std::cmp::Reverse(l.ts_ms));
    let body = html! {
        div class="eyebrow" { "What dropped lately" }
        h1 { "Loot" }
        p class="lede" { "Every drop from the last " (data.raids.len()) " raids and what it went for. It is a record, not a price guide — there is deliberately no \"what things usually cost\" here." }
        div class="tablewrap" { table {
            thead { tr { th { "Item" } th { "Went to" } th class="num" { "DKP" } th { "Raid" } } }
            tbody { @for (r, l) in &all { tr { td { (item_link(data, &l.item)) } td { (name_link(&l.winner)) } td class="num brassx" { (l.cost) } td class="mut" { (r.name) " · " (ago(data.generated_ms, r.date_ms)) } } } }
        } }
        (discord_box("Disputing a line? Officers use /searchlogs"))
    };
    layout_full("Loot", "loot", body, false, true)
}

/// The kill board: every boss the ledger knows a kill for, most kills first.
pub fn kills(data: &SiteData) -> String {
    let total: usize = data.kill_board.iter().map(|r| r.kills).sum();
    let body = html! {
        div class="eyebrow" { "The kill board" }
        h1 { "Kills" }
        p class="lede" { (total) " kills of " (data.kill_board.len()) " bosses, from the raids the bot has recorded. Counted from the DPS meters and the server's lockout notices at " code { "/endraid" } " — bosses from the officers' table only, never trash." }
        @if data.kill_board.is_empty() { p class="empty" { "No kill recorded yet. The first raid ended with the meters running will start the board." } } @else {
            div class="tablewrap" { table {
                thead { tr { th { "Boss" } th { "As we call it" } th class="num" { "Kills" } th { "First" } th { "Last" } } }
                tbody { @for r in &data.kill_board { tr {
                    td { (r.target) }
                    td { (r.name) }
                    td class="num brassx" { (r.kills) }
                    td class="mut" { (day(r.first_ms)) }
                    td class="mut" { a href={ "/raid/" (enc(&r.last_raid)) } { (day(r.last_ms)) } }
                } } }
            } }
        }
        (discord_box("A boss missing from the table? Officers edit raid-bosses.yaml"))
    };
    layout_full("Kills", "kills", body, false, true)
}

pub fn item(data: &SiteData, name: &str) -> String {
    let it: Option<&ItemView> = data.items.get(name);
    let body = html! {
        div class="read" {
            div class="eyebrow" { "Item" }
            h1 { (name) @if let Some(u) = it.and_then(|i| i.url.as_ref()) { " " a href=(u) target="_blank" rel="noopener" style="font-size:13px;font-weight:400" { "pqdi ↗" } } }
            @if let Some(d) = it.and_then(|i| i.data.as_ref()) { pre style="white-space:pre-wrap;font:13px/1.4 inherit;color:var(--muted);margin:0 0 14px" { (d) } }
            h2 { "Every time it dropped" }
            @match it.map(|i| &i.history) {
                Some(h) if !h.is_empty() => div class="tablewrap" { table {
                    thead { tr { th { "Went to" } th class="num" { "DKP" } th { "Raid" } } }
                    tbody { @for a in h { tr { td { (name_link(&a.winner)) } td class="num brassx" { (a.cost) } td class="mut" { (a.raid) " · " (ago(data.generated_ms, a.ts_ms)) } } } }
                } },
                _ => p class="empty" { "Never charged in the ledger." },
            }
            p class="mut" style="font-size:13px;margin-top:12px" { "This is the ledger's own history for the item — what " code { "/searchlogs" } " would show an officer." }
        }
    };
    layout(name, "loot", body, false)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod aa_tests {
    use super::*;

    #[test]
    fn the_table_loads_and_the_cost_math_is_the_games() {
        let t = aa_table();
        assert!(t.len() > 200, "table loaded: {}", t.len());
        // Innate Stamina: cost 1, no increment, 5 ranks -> 5 points at max.
        let innate = t.values().find(|r| r.name == "Innate Stamina").unwrap();
        assert_eq!(aa_points_spent(innate.eqmacid, 5), 5);
        // A cost_inc ability charges cost, cost+inc, cost+2*inc...
        if let Some(r) = t.values().find(|r| r.cost_inc > 0 && r.max_level >= 3) {
            let expect = r.cost + (r.cost + r.cost_inc) + (r.cost + 2 * r.cost_inc);
            assert_eq!(aa_points_spent(r.eqmacid, 3), expect, "{}", r.name);
        }
        assert_eq!(aa_points_spent(9999, 3), 0, "unknown index counts nothing");
    }
}
