//! AVFoundation に渡す設定を作る。

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_core_foundation::CFString;
use objc2_foundation::{NSCopying, NSDictionary, NSString};

pub(crate) type Dictionary = NSDictionary<NSString, AnyObject>;

/// 古い macOS にない名前は `None` になる。対応する版では起きないので、抜けた項目は入れずに進む。
pub(crate) fn dictionary(
    entries: &[(Option<&'static NSString>, Retained<AnyObject>)],
) -> Retained<Dictionary> {
    let known: Vec<_> = entries
        .iter()
        .filter_map(|(key, value)| Some(((*key)?, value)))
        .collect();
    let keys: Vec<Retained<NSString>> = known.iter().map(|(key, _)| key.copy()).collect();
    let keys: Vec<&NSString> = keys.iter().map(|key| &**key).collect();
    let values: Vec<&AnyObject> = known.iter().map(|(_, value)| &***value).collect();
    NSDictionary::from_slices(&keys, &values)
}

/// CoreFoundation の名前を、`dictionary` に渡せる形にする。
pub(crate) fn key(name: &'static CFString) -> &'static NSString {
    // SAFETY: `CFString` と `NSString` は、同じものとして扱える（toll-free bridging）。
    unsafe { &*std::ptr::from_ref(name).cast::<NSString>() }
}
