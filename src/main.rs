use odysee_dl::config::Config;
use odysee_dl::event::Event;
use odysee_dl::run;

use regex::Regex;

fn main() {
    // Get actual channel urls
    let re = Regex::new(r#"https?://odysee\.com/@[^:]+:[0-9a-f]+[^\s"'<>]*"#).unwrap();
    let page = ureq::get("https://thegatalog.com/")
        .call()
        .unwrap()
        .body_mut()
        .read_to_string()
        .unwrap();
    let urls = re
        .find_iter(&page)
        .map(|m| m.as_str().to_string())
        .collect::<Vec<String>>();
    println!("Found {} channel URLs", urls.len());

    for url in urls {
        let dirname = url
            .split("/@")
            .nth(1)
            .unwrap()
            .split(":")
            .nth(0)
            .unwrap();
        std::fs::create_dir_all(dirname).unwrap();
        let output_dir = std::path::PathBuf::from(dirname);
        let config = Config {
            url: url,
            output_dir: output_dir,
            resume: true,
        };

        let (tx, rx) = std::sync::mpsc::channel();
        let handle = std::thread::spawn(move || {
            run(config, tx.clone()).unwrap();
        });
        for msg in rx.iter() {
            render_event(&msg);
        }
        handle.join().unwrap();
    }
}

fn render_event(event: &Event) {
    use std::io::Write;
    match event {
        Event::GetChannelStarted(url) => {
            print!("Fetching channel: {}...", url);
            std::io::stdout().flush().ok();
        }
        Event::GetChannelFailed(url, err) => eprintln!("\nFailed to fetch channel {}: {}", url, err),
        Event::GetChannelFinished(_) => println!(" Done"),
        Event::GetPostsStarted(url) => {
            print!("Fetching posts from: {}...", url);
            std::io::stdout().flush().ok();
        }
        Event::GetPostsFailed(url, err) => eprintln!("\nFailed to fetch posts from {}: {}", url, err),
        Event::GetPostsFinished(_) => println!(" Done"),
        Event::DownloadPostStarted(name) => {
            print!("Downloading: {}...", name);
            std::io::stdout().flush().ok();
        }
        Event::DownloadPostFailed(_, err) => println!(" Failed: {}", err),
        Event::DownloadPostSkipped(_) => println!(" Skipped"),
        Event::DownloadPostFinished(_) => println!(" Done"),
        Event::RateLimited(ctx) => println!("\nRate limited ({}), waiting 60s...", ctx),
        Event::Done => println!("Done."),
    }
}
