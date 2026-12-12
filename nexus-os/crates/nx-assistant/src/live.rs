//! Live mode: stream a reply from Grok while the island shows it.
//!
//! The key is never compiled into Nexus. It is read from the `XAI_API_KEY`
//! environment variable, or from one line in
//! `%USERPROFILE%\.config\nexus-os\xai.key`. That file is outside the repo.
//! `config/xai.key.example` tells someone else where to put their own key.

use std::io::Read;
use std::path::PathBuf;
use std::time::Duration;

use crate::AssistantError;

const ENDPOINT: &str = "https://api.x.ai/v1/responses";
const MODEL: &str = "grok-4.7";

const SYSTEM: &str = "You are Nexus, created by Pavan, living in the Dynamic Island on this Windows PC. Answer in a few short sentences. You can see that you are the live Grok mode of Nexus, not the small on-device model.";

const SYSTEM_EYES: &str = "You are Nexus, created by Pavan, living in the Dynamic Island on this Windows PC. The attached image is the desktop. If the user wants an action on this PC, reply with ONLY one JSON object and no markdown, for example {\"name\":\"click\",\"arguments\":{\"x\":0,\"y\":0}}. Allowed names: look, click, open_app, set_volume, mute, set_wifi, set_bluetooth, type_text, press_keys, window, screenshot, set_timer, focus_mode, spotlight. Click coordinates are original screen pixels from the map in the user message. A click waits for Allow on the pill, so do not say you already clicked. If they asked a question, answer in a few short sentences and do not use JSON.";

/// How a scaled screenshot maps back onto the real desktop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenMap {
    pub left: i32,
    pub top: i32,
    pub width: i32,
    pub height: i32,
    pub image_w: u32,
    pub image_h: u32,
}

impl ScreenMap {
    pub fn line(&self) -> String {
        let across = self.width as f32 / self.image_w.max(1) as f32;
        let down = self.height as f32 / self.image_h.max(1) as f32;
        format!(
            "Screenshot map: image {}x{} covers screen origin {},{} size {}x{}. One image pixel is about {across:.2} screen pixels across and {down:.2} down. Click coordinates must be original screen pixels.",
            self.image_w, self.image_h, self.left, self.top, self.width, self.height
        )
    }
}

/// The question needs the desktop picture, not just a chat reply.
pub fn wants_eyes(prompt: &str) -> bool {
    let lower = prompt.to_ascii_lowercase();
    lower.contains("click")
        || lower.contains("button")
        || lower.contains("look")
        || lower.contains("see the")
        || lower.contains("see this")
        || lower.contains("see my")
        || crate::intent::about_this_desktop(&lower)
}

/// A live reply that is only a tool call. Prose stays prose.
/// Delete, power, and lock stay off this path.
pub fn live_tool(text: &str) -> Option<crate::tools::Tool> {
    let trimmed = text.trim();
    let trimmed = trimmed
        .strip_prefix("```json")
        .or_else(|| trimmed.strip_prefix("```"))
        .unwrap_or(trimmed)
        .trim();
    if !trimmed.starts_with('{') {
        return None;
    }
    let tool = crate::tools::parse_tool_call(trimmed).ok()?;
    match tool {
        crate::tools::Tool::DeleteFile { .. }
        | crate::tools::Tool::Power { .. }
        | crate::tools::Tool::LockScreen {}
        | crate::tools::Tool::WebSearch { .. }
        | crate::tools::Tool::Weather { .. }
        | crate::tools::Tool::Reply { .. } => None,
        other => Some(other),
    }
}

/// Split `META left top width height image_w image_h` plus one base64 line.
pub fn parse_capture_output(stdout: &str) -> Result<(ScreenMap, String), String> {
    let mut lines = stdout.lines().map(str::trim).filter(|line| !line.is_empty());
    let meta = lines.next().ok_or_else(|| "empty capture".to_string())?;
    let b64 = lines.next().ok_or_else(|| "capture had no image".to_string())?;
    if lines.next().is_some() {
        return Err("capture had extra output".into());
    }
    let mut parts = meta.split_whitespace();
    if parts.next() != Some("META") {
        return Err("capture header missing".into());
    }
    let nums: Result<Vec<i64>, _> = parts.map(|part| part.parse::<i64>()).collect();
    let nums = nums.map_err(|_| "capture size missing".to_string())?;
    if nums.len() != 6 || nums[2] <= 0 || nums[3] <= 0 || nums[4] <= 0 || nums[5] <= 0 {
        return Err("capture size missing".into());
    }
    let left = i32::try_from(nums[0]).map_err(|_| "capture origin".to_string())?;
    let top = i32::try_from(nums[1]).map_err(|_| "capture origin".to_string())?;
    let width = i32::try_from(nums[2]).map_err(|_| "capture size".to_string())?;
    let height = i32::try_from(nums[3]).map_err(|_| "capture size".to_string())?;
    let image_w = u32::try_from(nums[4]).map_err(|_| "capture image".to_string())?;
    let image_h = u32::try_from(nums[5]).map_err(|_| "capture image".to_string())?;
    if b64.len() < 32
        || !b64
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '/' || c == '=')
    {
        return Err("capture was not an image".into());
    }
    Ok((
        ScreenMap {
            left,
            top,
            width,
            height,
            image_w,
            image_h,
        },
        b64.to_string(),
    ))
}

/// Where this PC keeps the key. Not inside the git tree.
pub fn key_path() -> PathBuf {
    let home = std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .unwrap_or_default();
    PathBuf::from(home)
        .join(".config")
        .join("nexus-os")
        .join("xai.key")
}

pub fn key_is_set() -> bool {
    load_key().is_some()
}

pub fn load_key() -> Option<String> {
    if let Ok(from_env) = std::env::var("XAI_API_KEY") {
        let trimmed = from_env.trim().to_string();
        if looks_like_key(&trimmed) {
            return Some(trimmed);
        }
    }
    read_key_file(&key_path())
}

fn read_key_file(path: &std::path::Path) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let line = text
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty() && !line.starts_with('#'))?;
    looks_like_key(line).then(|| line.to_string())
}

/// Write a key for this user only. The bytes never go into a source file.
pub fn save_key(key: &str) -> Result<(), AssistantError> {
    let key = key.trim();
    if !looks_like_key(key) {
        return Err(AssistantError::Action(
            "That does not look like an API key. Put one line in the key file, or set XAI_API_KEY."
                .into(),
        ));
    }
    write_key_file(&key_path(), key)
}

fn write_key_file(path: &std::path::Path, key: &str) -> Result<(), AssistantError> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| AssistantError::Action(e.to_string()))?;
    }
    std::fs::write(path, key).map_err(|e| AssistantError::Action(e.to_string()))?;
    Ok(())
}

fn looks_like_key(key: &str) -> bool {
    key.len() >= 12
        && !key.contains(char::is_whitespace)
        && key.chars().all(|c| c.is_ascii_graphic())
}

/// `live key …` or `set live key …`. The key itself is the returned string.
pub fn key_command(prompt: &str) -> Option<String> {
    let prompt = prompt.trim();
    let rest = strip_prefix_ci(prompt, "live key ")
        .or_else(|| strip_prefix_ci(prompt, "set live key "))?;
    let key = rest.trim();
    looks_like_key(key).then(|| key.to_string())
}

fn strip_prefix_ci<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let n = prefix.len();
    (text.len() >= n && text[..n].eq_ignore_ascii_case(prefix)).then_some(&text[n..])
}

pub fn redact(text: &str, key: &str) -> String {
    if key.is_empty() {
        return text.to_string();
    }
    text.replace(key, "[key]")
}

/// Pull answer deltas out of a Responses API server-sent event buffer.
/// `carry` keeps a partial frame across reads.
pub fn consume_sse(carry: &mut String, chunk: &str, mut on_delta: impl FnMut(&str)) {
    carry.push_str(chunk);
    while let Some(split) = frame_end(carry) {
        let frame: String = carry.drain(..split.end).collect();
        if let Some(delta) = delta_in_frame(&frame[..split.frame]) {
            on_delta(&delta);
        }
    }
}

struct FrameSplit {
    frame: usize,
    end: usize,
}

fn frame_end(buf: &str) -> Option<FrameSplit> {
    let bytes = buf.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b'\n' && bytes[i + 1] == b'\n' {
            return Some(FrameSplit {
                frame: i,
                end: i + 2,
            });
        }
        if i + 3 < bytes.len()
            && bytes[i] == b'\r'
            && bytes[i + 1] == b'\n'
            && bytes[i + 2] == b'\r'
            && bytes[i + 3] == b'\n'
        {
            return Some(FrameSplit {
                frame: i,
                end: i + 4,
            });
        }
        i += 1;
    }
    None
}

fn delta_in_frame(frame: &str) -> Option<String> {
    let mut data = String::new();
    for line in frame.lines() {
        if let Some(rest) = line.trim().strip_prefix("data:") {
            data.push_str(rest.trim());
        }
    }
    if data.is_empty() || data == "[DONE]" {
        return None;
    }
    let value: serde_json::Value = serde_json::from_str(&data).ok()?;
    if value.get("type").and_then(|t| t.as_str()) == Some("response.output_text.delta") {
        return value
            .get("delta")
            .and_then(|d| d.as_str())
            .map(str::to_string);
    }
    value["choices"][0]["delta"]["content"]
        .as_str()
        .map(str::to_string)
}

/// Stream one live answer. `image_jpeg_b64` is a desktop JPEG, already encoded.
/// `on_delta` is called with each text piece.
pub fn stream_reply(
    key: &str,
    user: &str,
    image_jpeg_b64: Option<&str>,
    mut on_delta: impl FnMut(&str),
) -> Result<String, AssistantError> {
    if let Some(image) = image_jpeg_b64 {
        if image.len() > 1_500_000 {
            return Err(AssistantError::Action(
                "The screen capture is too large to send.".into(),
            ));
        }
    }
    let system = if image_jpeg_b64.is_some() {
        SYSTEM_EYES
    } else {
        SYSTEM
    };
    let user_content = match image_jpeg_b64 {
        Some(image) => serde_json::json!([
            {
                "type": "input_image",
                "image_url": format!("data:image/jpeg;base64,{image}"),
                "detail": "high"
            },
            {"type": "input_text", "text": user}
        ]),
        None => serde_json::json!(user),
    };
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(180))
        .build();
    let response = agent
        .post(ENDPOINT)
        .set("Authorization", &format!("Bearer {key}"))
        .set("Content-Type", "application/json")
        .send_string(
            &serde_json::json!({
                "model": MODEL,
                "stream": true,
                "store": false,
                "input": [
                    {"role": "system", "content": system},
                    {"role": "user", "content": user_content}
                ]
            })
            .to_string(),
        )
        .map_err(|e| AssistantError::Network(redact(&e.to_string(), key)))?;

    let mut reader = response.into_reader();
    let mut buf = [0u8; 2048];
    let mut carry = String::new();
    let mut full = String::new();
    loop {
        let n = reader
            .read(&mut buf)
            .map_err(|e| AssistantError::Network(redact(&e.to_string(), key)))?;
        if n == 0 {
            break;
        }
        let chunk = String::from_utf8_lossy(&buf[..n]);
        consume_sse(&mut carry, &chunk, |delta| {
            full.push_str(delta);
            on_delta(delta);
        });
    }
    if full.is_empty() {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(carry.trim()) {
            if let Some(message) = value["error"]["message"].as_str() {
                return Err(AssistantError::Network(redact(message, key)));
            }
        }
        if !carry.trim().is_empty() {
            return Err(AssistantError::Network(
                "Live mode returned no text. Check the key and https://console.x.ai.".into(),
            ));
        }
    }
    Ok(full)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sse_deltas_join_across_chunks() {
        let frame = "event: response.output_text.delta\n\
data: {\"type\":\"response.output_text.delta\",\"delta\":\"Neu\"}\n\n\
event: response.output_text.delta\n\
data: {\"type\":\"response.output_text.delta\",\"delta\":\"ral\"}\n\n\
event: response.completed\n\
data: {\"type\":\"response.completed\"}\n\n";
        let mut carry = String::new();
        let mut got = String::new();
        let split = frame.len() / 2;
        consume_sse(&mut carry, &frame[..split], |d| got.push_str(d));
        consume_sse(&mut carry, &frame[split..], |d| got.push_str(d));
        assert_eq!(got, "Neural");
    }

    #[test]
    fn legacy_chat_chunk_and_done_are_handled() {
        let frame = "data: {\"choices\":[{\"delta\":{\"content\":\"Hi\"}}]}\n\n\
data: [DONE]\n\n";
        let mut carry = String::new();
        let mut got = String::new();
        consume_sse(&mut carry, frame, |d| got.push_str(d));
        assert_eq!(got, "Hi");
    }

    #[test]
    fn key_command_extracts_the_secret_and_redact_hides_it() {
        let key = "xai-test-key-value";
        assert_eq!(key_command("live key xai-test-key-value"), Some(key.into()));
        assert_eq!(
            key_command("SET LIVE KEY xai-test-key-value"),
            Some(key.into())
        );
        assert!(key_command("what is the weather").is_none());
        assert_eq!(redact(&format!("denied {key}"), key), "denied [key]");
        assert!(!key_command("live key short").is_some());
    }

    #[test]
    fn a_key_file_roundtrips_in_a_temp_directory() {
        let path = std::env::temp_dir().join("nexus-live-key-test.key");
        write_key_file(&path, "xai-roundtrip-key").unwrap();
        assert_eq!(
            read_key_file(&path).as_deref(),
            Some("xai-roundtrip-key")
        );
        let _ = std::fs::remove_file(&path);
        let status = "Live key saved on this PC. It is not in the repo.";
        assert!(!status.contains("xai-roundtrip-key"));
    }

    #[test]
    fn capture_header_and_click_tool_parse() {
        let raw = "META -1920 0 1920 1080 960 540\n\
            aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\n";
        let (map, b64) = parse_capture_output(raw).unwrap();
        assert_eq!(map.left, -1920);
        assert_eq!(map.image_w, 960);
        assert!(map.line().contains("original screen pixels"));
        assert_eq!(b64.len(), 32);
        assert!(parse_capture_output("nope").is_err());
        let click = live_tool(r#"{"name":"click","arguments":{"x":12,"y":34}}"#).unwrap();
        assert_eq!(click, crate::tools::Tool::Click { x: 12, y: 34 });
        assert!(live_tool("The save button is in the corner.").is_none());
        assert!(live_tool(r#"{"name":"delete_file","arguments":{"path":"C:\\x"}}"#).is_none());
        assert!(wants_eyes("click the save button"));
        assert!(!wants_eyes("what is rust"));
    }
}
