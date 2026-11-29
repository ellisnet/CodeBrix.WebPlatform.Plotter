//! THE REFERENCE PICTURES beside the live plots. The pictures of the catalogue's models drawn by the .NET library are
//! NOT part of this sample (MAINTAINER-README.txt says where a maintainer finds them): a person who has them chooses
//! their folder in the page (a file chooser; the browser reads the files, nothing is sent anywhere), and every gallery
//! plot whose catalogue id has a picture `<id>.png` in that folder (or below it) shows it beside the live plot. The
//! pictures are kept for the visit (in memory, as data addresses) and shared by every gallery page.

use std::collections::BTreeMap;

use dioxus::prelude::*;

/// The chosen pictures: catalogue id -> a `data:image/png;base64,...` address.
#[derive(Clone, Copy)]
pub struct ReferencePictures(pub Signal<BTreeMap<String, String>>);

/// Provides the (empty) set of pictures to the application (call once, in the application's root component).
pub fn provide() {
    use_context_provider(|| ReferencePictures(Signal::new(BTreeMap::new())));
}

/// The picture of a catalogue id, when one was chosen.
pub fn picture(id: &str) -> Option<String> {
    let pictures: ReferencePictures = use_context();
    let map = pictures.0.read();
    map.get(id).cloned()
}

/// The chooser above a gallery page: pick the folder of the reference pictures, or forget them.
#[component]
pub fn ReferenceChooser() -> Element {
    let ReferencePictures(mut pictures) = use_context();
    let mut status = use_signal(String::new);
    let count = pictures.read().len();
    let choose = move |event: FormEvent| {
        let files = event.files();
        spawn(async move {
            let mut found = BTreeMap::new();
            let mut ignored = 0usize;
            for file in files {
                let name = file.name();
                let Some(id) = name.strip_suffix(".png") else {
                    ignored += 1;
                    continue;
                };
                if crate::pages::entry(id).is_none() {
                    ignored += 1;
                    continue;
                }
                match file.read_bytes().await {
                    Ok(bytes) => {
                        found.insert(id.to_string(), format!("data:image/png;base64,{}", base64(&bytes)));
                    }
                    Err(error) => status.set(format!("{name} could not be read: {error}")),
                }
            }
            status.set(format!("{} pictures of gallery plots found ({ignored} other files left out).", found.len()));
            pictures.set(found);
        });
    };
    rsx! {
        div { id: "reference-chooser", class: "mt-3 flex flex-wrap items-center gap-3 rounded border border-slate-200 bg-slate-50 px-3 py-2 text-sm",
            span { class: "text-slate-700", "Reference pictures (the .NET library's drawing of each model, for comparing by eye):" }
            label { class: "cursor-pointer rounded bg-indigo-600 px-3 py-1 text-white",
                "Choose their folder"
                input { id: "reference-folder", class: "hidden", r#type: "file", accept: "image/png", multiple: true, directory: true, onchange: choose }
            }
            if count > 0 {
                button {
                    id: "reference-forget",
                    class: "rounded border border-slate-300 px-3 py-1",
                    onclick: move |_| {
                        pictures.set(BTreeMap::new());
                        status.set(String::new());
                    },
                    "Hide the pictures"
                }
            }
            span { id: "reference-status", class: "text-slate-500", "{status}" }
        }
    }
}

/// Standard base64 (with padding) of `bytes`, for a data address.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for (i, shift) in [18u32, 12, 6, 0].into_iter().enumerate() {
            if i <= chunk.len() {
                out.push(ALPHABET[((n >> shift) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The self-test's check of [`base64`] against known encodings (RFC 4648's test vectors).
pub fn base64_matches_the_standard() -> bool {
    [("", ""), ("f", "Zg=="), ("fo", "Zm8="), ("foo", "Zm9v"), ("foob", "Zm9vYg=="), ("fooba", "Zm9vYmE="), ("foobar", "Zm9vYmFy")].iter().all(|(input, want)| base64(input.as_bytes()) == *want)
}
