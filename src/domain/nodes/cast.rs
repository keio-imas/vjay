use crate::{
    builtins::SignalNode,
    capabilities::Capabilities,
    execution::{TextKernel, empty_text},
    node::{Node, NodeDescriptor, Parameter as P},
    port::Port,
    registry::NodeRegistry,
    settings::NodeSettings,
    transport::timecode,
};
use std::{io::Write, sync::Arc};

static NUMBER: NodeDescriptor = NodeDescriptor {
    type_id: "NumberToText",
    name: "Cast / Number to Text",
    category: "Utility",
    capabilities: Capabilities::NONE,
    inputs: &[],
    outputs: &[Port::text("Text")],
    parameters: &[
        P::new("Value", -1e12, 1e12, 0.),
        P::new("Format", 0., 2., 0.).choices(&["Auto", "Fixed decimals", "Timecode (seconds)"]),
        P::new("Decimals", 0., 9., 2.),
    ],
};
static TEXT: NodeDescriptor = NodeDescriptor {
    type_id: "TextToNumber",
    name: "Cast / Text to Number",
    category: "Utility",
    capabilities: Capabilities::NONE,
    inputs: &[Port::text("Text")],
    outputs: &[Port::scalar("Value"), Port::scalar("Valid")],
    parameters: &[P::new("Fallback", -1e6, 1e6, 0.)],
};
static FILE: NodeDescriptor = NodeDescriptor {
    type_id: "FileToText",
    name: "Cast / File to Text",
    category: "Utility",
    capabilities: Capabilities::NONE,
    inputs: &[Port::file("File")],
    outputs: &[
        Port::text("Name"),
        Port::text("Stem"),
        Port::text("Extension"),
        Port::text("Path"),
    ],
    parameters: &[],
};

fn emit(cache: &mut Arc<str>, value: &str) -> Arc<str> {
    if cache.as_ref() != value {
        *cache = Arc::from(value);
    }
    cache.clone()
}
struct NumberToText;
impl Node for NumberToText {
    fn descriptor(&self) -> &'static NodeDescriptor {
        &NUMBER
    }
    fn text(&self, _: &NodeSettings) -> Option<TextKernel> {
        Some(TextKernel {
            state: vec![empty_text()],
            evaluate: |c, state, out| {
                let p = c.parameters;
                // The longest finite f32 in fixed notation fits in 64 bytes.
                let mut bytes = [0u8; 64];
                let mut writer = std::io::Cursor::new(&mut bytes[..]);
                let value = p[0];
                let result = match p[1].round() as u8 {
                    1 => write!(
                        writer,
                        "{value:.precision$}",
                        precision = p[2].round() as usize
                    ),
                    2 => write!(writer, "{}", timecode(value as f64)),
                    _ => write!(writer, "{value}"),
                };
                let n = writer.position() as usize;
                if result.is_ok()
                    && let Ok(label) = std::str::from_utf8(&bytes[..n])
                {
                    out[0] = emit(&mut state[0], label);
                }
            },
        })
    }
}

fn parse(input: &str) -> Option<f32> {
    let s = input.trim();
    if !s.contains(':') {
        return s.parse::<f32>().ok().filter(|v| v.is_finite());
    }
    let mut parts = s.strip_prefix('-').unwrap_or(s).split(':');
    let h = parts.next()?.parse::<u32>().ok()?;
    let m = parts.next()?.parse::<u8>().ok()?;
    let seconds = parts.next()?.parse::<f64>().ok()?;
    if m >= 60 || !(0.0..60.0).contains(&seconds) || parts.next().is_some() {
        return None;
    }
    let value = (h as f64 * 3600. + m as f64 * 60. + seconds) as f32;
    Some(if s.starts_with('-') { -value } else { value })
}

struct FileToText;
impl Node for FileToText {
    fn descriptor(&self) -> &'static NodeDescriptor {
        &FILE
    }
    fn text(&self, _: &NodeSettings) -> Option<TextKernel> {
        Some(TextKernel {
            state: vec![empty_text(); 4],
            evaluate: |c, state, out| {
                let Some(path) = c.files[0].as_deref() else {
                    return;
                };
                let parts = [
                    path.file_name(),
                    path.file_stem(),
                    path.extension(),
                    Some(path.as_os_str()),
                ];
                for ((o, cache), part) in out.iter_mut().zip(state).zip(parts) {
                    *o = emit(cache, &part.unwrap_or_default().to_string_lossy());
                }
            },
        })
    }
}

pub(crate) fn register(r: &mut NodeRegistry) {
    r.register(NumberToText).expect("valid numeric cast");
    r.register(FileToText).expect("valid file cast");
    r.register(SignalNode {
        descriptor: &TEXT,
        tap: None,
        cells: 0,
        evaluate: |c, _, out| {
            let value = c.text_inputs[0].as_deref().and_then(parse);
            out.copy_from_slice(&[value.unwrap_or(c.parameters[0]), f32::from(value.is_some())]);
        },
    })
    .expect("valid text cast");
}
