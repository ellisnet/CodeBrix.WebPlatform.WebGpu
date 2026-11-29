// ===============================================================================================
// NOTICE OF CHANGE (Apache License, Version 2.0, section 4(b)): this file is MODIFIED from the
// crates.io release of web-sys 0.3.107 by the CodeBrix.WebPlatform project. Lines
// `#[cfg(web_sys_unstable_apis)]` were removed from declarations that only add to the stable
// interface, so that those declarations compile without that build setting. Apart from this
// notice, nothing else in the file was changed. Every line removed, and every such line kept
// with its reason, is recorded in the CodeBrix.WebPlatform repository
// (https://github.com/ellisnet/CodeBrix.WebPlatform), in
// src/CodeBrix.WebPlatform.FrontendBuilder/Rust/vendoring/web-sys/RELEASE-RECORD.txt.
// ===============================================================================================
#![allow(unused_imports)]
#![allow(clippy::all)]
use wasm_bindgen::prelude::*;
#[wasm_bindgen]
#[doc = "The `XrHandJoint` enum."]
#[doc = ""]
#[doc = "*This API requires the following crate features to be activated: `XrHandJoint`*"]
#[doc = ""]
#[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
#[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XrHandJoint {
    Wrist = "wrist",
    ThumbMetacarpal = "thumb-metacarpal",
    ThumbPhalanxProximal = "thumb-phalanx-proximal",
    ThumbPhalanxDistal = "thumb-phalanx-distal",
    ThumbTip = "thumb-tip",
    IndexFingerMetacarpal = "index-finger-metacarpal",
    IndexFingerPhalanxProximal = "index-finger-phalanx-proximal",
    IndexFingerPhalanxIntermediate = "index-finger-phalanx-intermediate",
    IndexFingerPhalanxDistal = "index-finger-phalanx-distal",
    IndexFingerTip = "index-finger-tip",
    MiddleFingerMetacarpal = "middle-finger-metacarpal",
    MiddleFingerPhalanxProximal = "middle-finger-phalanx-proximal",
    MiddleFingerPhalanxIntermediate = "middle-finger-phalanx-intermediate",
    MiddleFingerPhalanxDistal = "middle-finger-phalanx-distal",
    MiddleFingerTip = "middle-finger-tip",
    RingFingerMetacarpal = "ring-finger-metacarpal",
    RingFingerPhalanxProximal = "ring-finger-phalanx-proximal",
    RingFingerPhalanxIntermediate = "ring-finger-phalanx-intermediate",
    RingFingerPhalanxDistal = "ring-finger-phalanx-distal",
    RingFingerTip = "ring-finger-tip",
    PinkyFingerMetacarpal = "pinky-finger-metacarpal",
    PinkyFingerPhalanxProximal = "pinky-finger-phalanx-proximal",
    PinkyFingerPhalanxIntermediate = "pinky-finger-phalanx-intermediate",
    PinkyFingerPhalanxDistal = "pinky-finger-phalanx-distal",
    PinkyFingerTip = "pinky-finger-tip",
}
