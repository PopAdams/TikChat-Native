pub const FINISHED: &str = "LIVE sudah berakhir.";
use serde_json::Value;
use std::time::{Duration, Instant};
use tiktok_live_connector_rust::{
    ConnectionOptions, Error, Event, TikTokLiveConnection, WebcastEvent as W,
};
use tokio::sync::{broadcast::error::RecvError, mpsc, oneshot};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Chat,
    Join,
    Like,
    Follow,
    Gift,
    Share,
}

#[derive(Clone, Debug)]
pub struct Line {
    pub kind: Kind,
    pub handle: String,
    pub diamonds: u64,
    pub first: bool,
    pub mention: bool,
    pub stamp: String,
    pub serial: u64,
    pub initial: bool,
    pub name: String,
    pub body: String,
    pub id: String,
    pub merged_ids: Vec<String>,
    pub uid: String,
    pub count: u64,
    pub at: Instant,
    pub moderator: bool,
    pub level: u64,
    pub fan_level: u64,
}
impl Line {
    pub fn new(kind: Kind, name: &str, body: &str) -> Self {
        Self {
            kind,
            handle: String::new(),
            diamonds: 0,
            first: false,
            mention: false,
            serial: 0,
            initial: false,
            stamp: {
                let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
                format!("{:02}:{:02}", t.wHour, t.wMinute)
            },
            name: name.into(),
            body: body.into(),
            id: String::new(),
            merged_ids: Vec::new(),
            uid: String::new(),
            count: 1,
            at: Instant::now(),
            moderator: false,
            level: 0,
            fan_level: 0,
        }
    }
}

#[derive(Debug)]
pub enum Update {
    Connected,
    Activity,
    Stalled,
    Waiting(String),
    Retry(u64),
    End(String),
    Line(Line),
    Viewers(u64),
    Likes(u64),
    Remove(Vec<String>, Vec<String>),
    Skipped(u64),
}

pub fn username(input: &str) -> Option<String> {
    let s = input.trim();
    let user = if s.contains('/') {
        let url = url::Url::parse(&if s.contains("://") {
            s.to_owned()
        } else {
            format!("https://{s}")
        })
        .ok()?;
        if !matches!(url.scheme(), "https" | "http")
            || !matches!(
                url.host_str(),
                Some("tiktok.com" | "www.tiktok.com" | "m.tiktok.com")
            )
        {
            return None;
        }
        let path = url.path().trim_end_matches('/');
        path.strip_suffix("/live")
            .unwrap_or(path)
            .strip_prefix("/@")?
            .to_owned()
    } else {
        s.strip_prefix('@').unwrap_or(s).to_owned()
    };
    (matches!(user.len(), 1..=64)
        && user
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._".contains(&b)))
    .then_some(user)
}

fn num(v: &Value) -> Option<u64> {
    v.as_u64().or_else(|| v.as_str()?.parse().ok())
}
fn id(v: &Value) -> String {
    if let Some(x) = v.as_str() {
        x.to_owned()
    } else {
        v.as_u64().map(|x| x.to_string()).unwrap_or_default()
    }
}
fn ids(v: &Value) -> Vec<String> {
    v.as_array()
        .into_iter()
        .flatten()
        .map(id)
        .filter(|x| !x.is_empty())
        .collect()
}
fn first<'a>(v: &'a Value, keys: &[&str]) -> Option<&'a str> {
    keys.iter()
        .filter_map(|k| v.pointer(k)?.as_str())
        .map(str::trim)
        .find(|x| !x.is_empty())
}
fn clean(s: &str, n: usize) -> String {
    s.chars()
        .take(n)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

pub fn decode(event: W, data: &Value, initial: bool) -> Option<Update> {
    let (kind, body) = match event {
        W::StreamEnd => return Some(Update::End(FINISHED.into())),
        W::RoomUser => {
            return Some(Update::Viewers(
                num(&data["total"]).or_else(|| num(&data["viewerCount"]))?,
            ));
        }
        W::ImDelete => {
            return Some(Update::Remove(
                ids(&data["deleteMsgIds"]),
                ids(&data["deleteUserIds"]),
            ));
        }
        W::Chat => (
            Kind::Chat,
            clean(
                first(
                    data,
                    &[
                        "/content",
                        "/comment",
                        "/displayText/defaultPattern",
                        "/common/displayText/defaultPattern",
                    ],
                )?,
                2000,
            ),
        ),
        _ if initial => return None,
        W::Member => (Kind::Join, "bergabung".into()),
        W::Share => (Kind::Share, "membagikan LIVE".into()),
        W::Follow => (Kind::Follow, "mengikuti LIVE".into()),
        W::Like => (Kind::Like, "like".into()),
        W::Gift => {
            let gift = data
                .get("giftDetails")
                .or_else(|| data.get("gift"))
                .unwrap_or(data);
            if num(&data["giftType"])
                .or_else(|| num(&gift["giftType"]))
                .or_else(|| num(&gift["type"]))
                == Some(1)
                && data["repeatEnd"] != true
                && num(&data["repeatEnd"]).unwrap_or_default() == 0
            {
                return None;
            }
            let name = first(gift, &["/giftName", "/name"])
                .or_else(|| first(data, &["/giftName", "/extendedGiftInfo/giftName"]))
                .unwrap_or("gift");
            (Kind::Gift, format!("mengirim {}", clean(name, 64)))
        }
        _ => return None,
    };
    let user = data.get("user").unwrap_or(data);
    let name = first(
        user,
        &["/nickname", "/displayName", "/uniqueId", "/displayId"],
    )
    .unwrap_or("Penonton");
    let mut line = Line::new(kind, &clean(name.trim_start_matches('@'), 64), &body);
    line.initial = initial;
    line.handle = first(user, &["/displayId", "/uniqueId"])
        .map(|s| clean(s.trim_start_matches('@'), 64).to_ascii_lowercase())
        .unwrap_or_default();
    line.diamonds = num(&data["gift"]["diamondCount"])
        .or_else(|| num(&data["giftDetails"]["diamondCount"]))
        .unwrap_or(0);
    line.id = id(&data["common"]["msgId"]);
    line.uid = id(user.get("userId").unwrap_or(&user["id"]));
    line.moderator =
        user["userAttr"]["isAdmin"] == true || user["userAttr"]["isSuperAdmin"] == true;
    line.level = num(&user["payGrade"]["level"]).unwrap_or(0);
    line.fan_level = num(&user["fansClub"]["data"]["level"])
        .or_else(|| num(&user["fansClubInfo"]["fansLevel"]))
        .unwrap_or(0);
    if matches!(kind, Kind::Like | Kind::Gift) {
        line.count = num(&data[if kind == Kind::Like {
            "count"
        } else {
            "repeatCount"
        }])
        .unwrap_or(1)
        .max(1);
    }
    Some(Update::Line(line))
}

pub struct Session {
    pub inbox: mpsc::Receiver<Update>,
    _stop: oneshot::Sender<()>,
}

impl Session {
    pub fn start(name: String, wait: bool, persistent: bool) -> Self {
        let (tx, inbox) = mpsc::channel(256);
        let (_stop, cancel) = oneshot::channel();
        std::thread::spawn(move || {
            let Ok(rt) = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            else {
                return;
            };
            rt.block_on(async {
                tokio::select! {
                    _=cancel=>{},
                    msg=listen(name,&tx,wait,persistent)=>{let _=tx.send(Update::End(msg)).await;}
                }
            })
        });
        Session { inbox, _stop }
    }
}

fn problem(e: &Error) -> String {
    match e {
        Error::UserOffline => "Akun belum LIVE. Coba lagi saat siaran.".into(),
        Error::InvalidUniqueId(_) => "Periksa username TikTok.".into(),
        Error::RateLimit { retry_after, .. } => format!(
            "Koneksi dibatasi. Coba lagi dalam {} detik.",
            retry_after.as_secs().max(1)
        ),
        Error::SignApi { status, .. } => {
            format!("Layanan koneksi LIVE bermasalah (HTTP {status}).")
        }
        Error::PremiumFeature(_) | Error::AuthenticatedWebSocket(_) => {
            "Layanan membatasi akses LIVE ini.".into()
        }
        Error::ConnectTimeout => "Koneksi terlalu lama. Coba lagi.".into(),
        Error::WebSocket(_) => "Sambungan LIVE gagal. Coba lagi.".into(),
        _ => "LIVE tidak bisa diakses. Cek akun dan jaringan.".into(),
    }
}
// A status lookup can fail on an active public stream. The normal connector
// does its own room discovery. Explicit access and rate limits always take precedence.
fn terminal(e: &Error) -> Option<&Error> {
    match e {
        Error::Composite { causes, .. } => causes.iter().find_map(terminal),
        Error::RateLimit { .. }
        | Error::InvalidUniqueId(_)
        | Error::PremiumFeature(_)
        | Error::SignApi { .. }
        | Error::AuthenticatedWebSocket(_)
        | Error::Configuration(_) => Some(e),
        Error::Http(h)
            if h.status()
                .is_some_and(|s| matches!(s.as_u16(), 401 | 403 | 429)) =>
        {
            Some(e)
        }
        _ => None,
    }
}
fn can_connect(status: Result<bool, Error>) -> Result<bool, String> {
    match status {
        Ok(active) => Ok(active),
        Err(Error::UserOffline) => Ok(false),
        Err(e) => {
            if let Some(reason) = terminal(&e) {
                Err(problem(reason))
            } else {
                Ok(true)
            }
        }
    }
}
async fn listen(name: String, tx: &mpsc::Sender<Update>, wait: bool, persistent: bool) -> String {
    let mut options = ConnectionOptions {
        connect_timeout: Duration::from_secs(25),
        event_capacity: 256,
        ..Default::default()
    };
    options.deserialize_config.include_message_types = Some(
        [
            "WebcastChatMessage",
            "WebcastImDeleteMessage",
            "WebcastRoomUserSeqMessage",
            "WebcastMemberMessage",
            "WebcastGiftMessage",
            "WebcastLikeMessage",
            "WebcastSocialMessage",
            "WebcastControlMessage",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
    );
    options.deserialize_config.show_base64_on_decode_error = false;
    options.deduplication.max_bytes = 1024 * 1024;
    options.deduplication.capacity = 1024;
    let mut client = match TikTokLiveConnection::new(&name, options) {
        Ok(c) => c,
        Err(e) => return problem(&e),
    };
    let mut attempt = 0;
    let mut connected_once = false;
    loop {
        if wait && !connected_once {
            loop {
                match can_connect(client.fetch_is_live().await) {
                    Ok(true) => break,
                    Err(msg) => return msg,
                    Ok(false) => {}
                }
                if tx
                    .send(Update::Waiting("Menunggu LIVE · cek tiap 60 dtk".into()))
                    .await
                    .is_err()
                {
                    return String::new();
                }
                tokio::time::sleep(Duration::from_secs(60)).await;
            }
        }
        let mut events = client.subscribe();
        if let Err(e) = client.connect(None).await {
            if let Some(reason) = terminal(&e) {
                return problem(reason);
            }
            if !connected_once && wait {
                let msg = if matches!(e, Error::UserOffline) {
                    "Menunggu LIVE · cek tiap 60 dtk"
                } else {
                    "Sambungan gagal · cek lagi 60 dtk"
                };
                if tx.send(Update::Waiting(msg.into())).await.is_err() {
                    return String::new();
                }
                tokio::time::sleep(Duration::from_secs(60)).await;
                continue;
            }
            if connected_once && matches!(e, Error::UserOffline) {
                return FINISHED.into();
            }
            if !connected_once {
                return problem(&e);
            }
        } else {
            connected_once = true;
            let established = Instant::now();
            if tx.send(Update::Connected).await.is_err() {
                return String::new();
            }
            // Subscribe before connect to keep comments, but suppress old activity alerts.
            let mut initial = true;
            let mut pulse = Instant::now();
            loop {
                // Watch traffic, not the chat rate. Idle rooms still send control frames.
                let Ok(event) = tokio::time::timeout(Duration::from_secs(120), events.recv()).await
                else {
                    let _ = tx.send(Update::Stalled).await;
                    let _ = client.disconnect().await;
                    break;
                };
                if pulse.elapsed() >= Duration::from_secs(10) {
                    pulse = Instant::now();
                    let _ = tx.try_send(Update::Activity);
                }
                let change = match event {
                    Ok(Event::Connected(_)) => {
                        initial = false;
                        continue;
                    }
                    Ok(Event::Disconnected { .. }) | Err(RecvError::Closed) => break,
                    Err(RecvError::Lagged(n)) => {
                        initial = false;
                        Some(Update::Skipped(n))
                    }
                    Ok(Event::Webcast { event, data }) => {
                        if event == W::StreamEnd {
                            return FINISHED.into();
                        }
                        if event == W::Like
                            && let Some(n) = num(&data["total"])
                        {
                            let _ = tx.try_send(Update::Likes(n));
                        }
                        decode(event, &data, initial).filter(|u| {
                            !initial
                                || attempt == 0
                                || !matches!(u,Update::Line(l) if l.id.is_empty())
                        })
                    }
                    _ => None,
                };
                if let Some(update) = change
                    && tx.send(update).await.is_err()
                {
                    return String::new();
                }
            }
            if established.elapsed() >= Duration::from_secs(30) {
                attempt = 0;
            }
            if client.state().stream_ended {
                return FINISHED.into();
            }
        }
        let Some(delay) = retry_delay(attempt, persistent) else {
            return "Sambungan terputus. Hubungkan lagi.".into();
        };
        attempt += 1;
        if tx.send(Update::Retry(delay)).await.is_err() {
            return String::new();
        }
        tokio::time::sleep(Duration::from_secs(delay)).await;
    }
}

pub fn retry_delay(attempt: usize, persistent: bool) -> Option<u64> {
    [15, 30, 60]
        .get(attempt)
        .copied()
        .or_else(|| persistent.then_some(60))
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn status_lookup_failures() {
        assert_eq!(can_connect(Ok(false)), Ok(false));
        assert_eq!(can_connect(Err(Error::UserOffline)), Ok(false));
        assert_eq!(can_connect(Err(Error::ConnectTimeout)), Ok(true));
        let composite = |error| Error::Composite {
            route: "status".into(),
            causes: vec![error],
        };
        assert!(can_connect(Err(composite(Error::PremiumFeature(String::new())))).is_err());
        assert!(
            can_connect(Err(composite(Error::RateLimit {
                retry_after: Duration::from_secs(60),
                reset_time_ms: None,
                agent_id: None,
                message: String::new(),
                request_id: None
            })))
            .is_err()
        );
    }
    #[test]
    fn public_names_only() {
        for s in [
            "@nama.saya",
            "nama.saya",
            "www.tiktok.com/@nama.saya/live?lang=id",
            "https://tiktok.com/@nama.saya/",
        ] {
            assert_eq!(username(s).as_deref(), Some("nama.saya"));
        }
        for s in [
            "tiktok.com.fake/@nama/live",
            "@",
            "hey you",
            "javascript:abc",
            "https://tiktok.com/@foo/x",
        ] {
            assert!(username(s).is_none())
        }
    }
    #[test]
    fn event_fields() {
        let j = json!({"user":{"nickname":"Alya","userId":"91"},"common":{"msgId":"12345678901234567890"},"content":"Halo","total":"123","count":5});
        let Some(Update::Line(row)) = decode(W::Chat, &j, true) else {
            panic!()
        };
        assert_eq!(
            (&row.name[..], &row.body[..], &row.id[..], &row.uid[..]),
            ("Alya", "Halo", "12345678901234567890", "91")
        );
        for e in [W::Member, W::Like, W::Follow, W::Gift] {
            assert!(decode(e, &j, true).is_none());
            assert!(matches!(decode(e, &j, false), Some(Update::Line(_))));
        }
        assert!(matches!(
            decode(W::RoomUser, &j, false),
            Some(Update::Viewers(123))
        ));
        assert!(matches!(
            decode(W::StreamEnd, &j, false),
            Some(Update::End(_))
        ));
        assert!(decode(W::Gift, &json!({"giftType":1,"repeatEnd":0}), false).is_none());
        assert!(
            matches!(decode(W::ImDelete,&json!({"deleteMsgIds":[23]}),false),Some(Update::Remove(a,_)) if a==["23"])
        );
    }
}
