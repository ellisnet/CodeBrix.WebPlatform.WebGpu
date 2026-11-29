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
use super::*;
use wasm_bindgen::prelude::*;
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = "::js_sys::Object", js_name = "PhotoCapabilities")]
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[doc = "The `PhotoCapabilities` dictionary."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `PhotoCapabilities`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub type PhotoCapabilities;
    #[doc = "Get the `fillLightMode` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `PhotoCapabilities`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "fillLightMode")]
    pub fn get_fill_light_mode(
        this: &PhotoCapabilities,
    ) -> Option<::js_sys::Array<::js_sys::JsString>>;
    #[doc = "Change the `fillLightMode` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `PhotoCapabilities`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "fillLightMode")]
    pub fn set_fill_light_mode(this: &PhotoCapabilities, val: &[::js_sys::JsString]);
    #[cfg(feature = "MediaSettingsRange")]
    #[doc = "Get the `imageHeight` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `MediaSettingsRange`, `PhotoCapabilities`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "imageHeight")]
    pub fn get_image_height(this: &PhotoCapabilities) -> Option<MediaSettingsRange>;
    #[cfg(feature = "MediaSettingsRange")]
    #[doc = "Change the `imageHeight` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `MediaSettingsRange`, `PhotoCapabilities`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "imageHeight")]
    pub fn set_image_height(this: &PhotoCapabilities, val: &MediaSettingsRange);
    #[cfg(feature = "MediaSettingsRange")]
    #[doc = "Get the `imageWidth` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `MediaSettingsRange`, `PhotoCapabilities`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "imageWidth")]
    pub fn get_image_width(this: &PhotoCapabilities) -> Option<MediaSettingsRange>;
    #[cfg(feature = "MediaSettingsRange")]
    #[doc = "Change the `imageWidth` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `MediaSettingsRange`, `PhotoCapabilities`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "imageWidth")]
    pub fn set_image_width(this: &PhotoCapabilities, val: &MediaSettingsRange);
    #[cfg(feature = "RedEyeReduction")]
    #[doc = "Get the `redEyeReduction` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `PhotoCapabilities`, `RedEyeReduction`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "redEyeReduction")]
    pub fn get_red_eye_reduction(this: &PhotoCapabilities) -> Option<RedEyeReduction>;
    #[cfg(feature = "RedEyeReduction")]
    #[doc = "Change the `redEyeReduction` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `PhotoCapabilities`, `RedEyeReduction`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "redEyeReduction")]
    pub fn set_red_eye_reduction(this: &PhotoCapabilities, val: RedEyeReduction);
}
impl PhotoCapabilities {
    #[doc = "Construct a new `PhotoCapabilities`."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `PhotoCapabilities`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn new() -> Self {
        #[allow(unused_mut)]
        let mut ret: Self = ::wasm_bindgen::JsCast::unchecked_into(::js_sys::Object::new());
        ret
    }
    #[deprecated = "Use `set_fill_light_mode()` instead."]
    pub fn fill_light_mode(&mut self, val: &[::js_sys::JsString]) -> &mut Self {
        self.set_fill_light_mode(val);
        self
    }
    #[cfg(feature = "MediaSettingsRange")]
    #[deprecated = "Use `set_image_height()` instead."]
    pub fn image_height(&mut self, val: &MediaSettingsRange) -> &mut Self {
        self.set_image_height(val);
        self
    }
    #[cfg(feature = "MediaSettingsRange")]
    #[deprecated = "Use `set_image_width()` instead."]
    pub fn image_width(&mut self, val: &MediaSettingsRange) -> &mut Self {
        self.set_image_width(val);
        self
    }
    #[cfg(feature = "RedEyeReduction")]
    #[deprecated = "Use `set_red_eye_reduction()` instead."]
    pub fn red_eye_reduction(&mut self, val: RedEyeReduction) -> &mut Self {
        self.set_red_eye_reduction(val);
        self
    }
}
impl Default for PhotoCapabilities {
    fn default() -> Self {
        Self::new()
    }
}
