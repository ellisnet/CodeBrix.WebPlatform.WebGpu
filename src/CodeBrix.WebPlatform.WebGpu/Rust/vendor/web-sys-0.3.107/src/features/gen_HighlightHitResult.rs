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
    #[wasm_bindgen(extends = "::js_sys::Object", js_name = "HighlightHitResult")]
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[doc = "The `HighlightHitResult` dictionary."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `HighlightHitResult`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub type HighlightHitResult;
    #[cfg(feature = "Highlight")]
    #[doc = "Get the `highlight` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `Highlight`, `HighlightHitResult`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "highlight")]
    pub fn get_highlight(this: &HighlightHitResult) -> Option<Highlight>;
    #[cfg(feature = "Highlight")]
    #[doc = "Change the `highlight` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `Highlight`, `HighlightHitResult`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "highlight")]
    pub fn set_highlight(this: &HighlightHitResult, val: &Highlight);
    #[cfg(feature = "AbstractRange")]
    #[doc = "Get the `ranges` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `AbstractRange`, `HighlightHitResult`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, getter = "ranges")]
    pub fn get_ranges(this: &HighlightHitResult) -> Option<::js_sys::Array<AbstractRange>>;
    #[cfg(feature = "AbstractRange")]
    #[doc = "Change the `ranges` field of this object."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `AbstractRange`, `HighlightHitResult`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    #[wasm_bindgen(method, setter = "ranges")]
    pub fn set_ranges(this: &HighlightHitResult, val: &[AbstractRange]);
}
impl HighlightHitResult {
    #[doc = "Construct a new `HighlightHitResult`."]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `HighlightHitResult`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn new() -> Self {
        #[allow(unused_mut)]
        let mut ret: Self = ::wasm_bindgen::JsCast::unchecked_into(::js_sys::Object::new());
        ret
    }
    #[cfg(feature = "Highlight")]
    #[deprecated = "Use `set_highlight()` instead."]
    pub fn highlight(&mut self, val: &Highlight) -> &mut Self {
        self.set_highlight(val);
        self
    }
    #[cfg(feature = "AbstractRange")]
    #[deprecated = "Use `set_ranges()` instead."]
    pub fn ranges(&mut self, val: &[AbstractRange]) -> &mut Self {
        self.set_ranges(val);
        self
    }
}
impl Default for HighlightHitResult {
    fn default() -> Self {
        Self::new()
    }
}
