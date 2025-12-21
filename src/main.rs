use notify_rust::Notification;
use rodio::OutputStreamBuilder;
use std::env;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Cursor};
use std::path::PathBuf;

fn main() {
    let mut args = env::args_os();
    let _ = args.next();
    let inbox_path = args.next().map(PathBuf::from).unwrap_or_else(|| {
        let mut path = env::home_dir()
            .expect("No inbox path was provided, and couldn't construct a default without being able to find a home directory");
        path.extend(["Mail", "INBOX"]);
        path
    });
    let mut new_mail_path = inbox_path.clone();
    new_mail_path.extend(["new"]);
    let mut cur_mail_path = inbox_path.clone();
    cur_mail_path.extend(["cur"]);

    let entries = fs::read_dir(new_mail_path)
        .unwrap()
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Vec<std::io::Result<PathBuf>>>();

    let notification_message = entries
        .iter()
        .map(|path| {
            path.as_ref()
                .ok()
                .and_then(|path| File::open(path).ok())
                .map(|file| {
                    let reader = BufReader::new(file);
                    let subject_line = reader.lines().find(|line| match line {
                        Ok(line) => line.starts_with("Subject: "),
                        Err(_) => false,
                    });

                    subject_line
                })
        })
        .filter_map(|component| component.unwrap_or(None).transpose().unwrap_or(None))
        .collect::<Vec<String>>()
        .join("\n");

    for path in &entries {
        if let Ok(path) = path {
            let mut new_path = cur_mail_path.clone();
            new_path.extend([path.file_name().unwrap()]);
            let _ = fs::rename(path, new_path);
        }
    }

    if entries.len() > 0 {
        let _ = Notification::new()
            .summary("New Mail")
            .body(&notification_message)
            .icon("mail-message-new")
            .show();

        let stream_handle = OutputStreamBuilder::open_default_stream();
        if let Ok(stream_handle) = stream_handle {
            let sound_data = include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/resources/ForYou04.wav"
            ));
            let sound_cursor = Cursor::new(sound_data);
            let sink = rodio::play(&stream_handle.mixer(), sound_cursor);
            if let Ok(sink) = sink {
                sink.sleep_until_end();
            }
        }
    }
}
