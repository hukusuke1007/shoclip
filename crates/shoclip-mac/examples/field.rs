//! 使っているアプリの、フォーカスのある部品を見る。キーは送らず、入力した中身も読まない。
//! `cargo run -p shoclip-mac --example field -- <秒数>`

#[cfg(target_os = "macos")]
fn main() {
    use objc2_foundation::{NSDate, NSRunLoop};
    use shoclip_core::attach::Place;
    use shoclip_mac::field::{focused, front, is_added_by_hand, is_allowed};
    use std::time::{Duration, Instant};

    let seconds = std::env::args().nth(1).and_then(|one| one.parse().ok());
    let until = Instant::now() + Duration::from_secs(seconds.unwrap_or(10));
    println!("手で足す macOS: {}", is_added_by_hand());
    for place in Place::ALL {
        println!("{}の許可: {}", place.name(), is_allowed(place));
    }
    let mut last = None;
    while Instant::now() < until {
        // 手前のアプリの替わりは、ここで届く。
        NSRunLoop::currentRunLoop().runUntilDate(&NSDate::dateWithTimeIntervalSinceNow(0.5));
        let began = Instant::now();
        let now = front().map(|target| (target.place, focused(target.pid)));
        if now != last {
            let took = began.elapsed();
            if let Some((place, field)) = &now {
                let takes = field.as_ref().is_some_and(|field| place.takes(field));
                println!("{place:?} 貼る: {takes}（{took:?}） {field:?}");
            }
            last = now;
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {}
