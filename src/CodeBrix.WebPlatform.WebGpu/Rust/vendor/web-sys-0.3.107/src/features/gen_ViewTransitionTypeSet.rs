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
    #[wasm_bindgen(
        extends = "::js_sys::Object",
        js_name = "ViewTransitionTypeSet",
        typescript_type = "ViewTransitionTypeSet"
    )]
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[doc = "The `ViewTransitionTypeSet` class."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/ViewTransitionTypeSet)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `ViewTransitionTypeSet`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub type ViewTransitionTypeSet;
    #[wasm_bindgen(method, getter, js_class = "ViewTransitionTypeSet", js_name = "size")]
    #[doc = "Getter for the `size` field of this object."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/ViewTransitionTypeSet/size)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `ViewTransitionTypeSet`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn size(this: &ViewTransitionTypeSet) -> u32;
    #[wasm_bindgen(method, js_class = "ViewTransitionTypeSet")]
    #[doc = "The `add()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/ViewTransitionTypeSet/add)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `ViewTransitionTypeSet`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn add(this: &ViewTransitionTypeSet, value: &str) -> ViewTransitionTypeSet;
    #[wasm_bindgen(method, js_class = "ViewTransitionTypeSet")]
    #[doc = "The `clear()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/ViewTransitionTypeSet/clear)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `ViewTransitionTypeSet`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn clear(this: &ViewTransitionTypeSet);
    #[wasm_bindgen(method, js_class = "ViewTransitionTypeSet")]
    #[doc = "The `delete()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/ViewTransitionTypeSet/delete)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `ViewTransitionTypeSet`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn delete(this: &ViewTransitionTypeSet, value: &str) -> bool;
    #[wasm_bindgen(catch, method, js_class = "ViewTransitionTypeSet", js_name = "forEach")]
    #[doc = "The `forEach()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/ViewTransitionTypeSet/forEach)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `ViewTransitionTypeSet`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn for_each(
        this: &ViewTransitionTypeSet,
        callback: &::js_sys::Function<fn(::js_sys::JsString) -> ::js_sys::Undefined>,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(method, js_class = "ViewTransitionTypeSet")]
    #[doc = "The `has()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/ViewTransitionTypeSet/has)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `ViewTransitionTypeSet`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn has(this: &ViewTransitionTypeSet, value: &str) -> bool;
    #[wasm_bindgen(method, js_class = "ViewTransitionTypeSet")]
    #[doc = "The `entries()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/ViewTransitionTypeSet/entries)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `ViewTransitionTypeSet`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn entries(
        this: &ViewTransitionTypeSet,
    ) -> ::js_sys::Iterator<::js_sys::ArrayTuple<(::js_sys::JsString, ::js_sys::JsString)>>;
    #[wasm_bindgen(method, js_class = "ViewTransitionTypeSet")]
    #[doc = "The `keys()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/ViewTransitionTypeSet/keys)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `ViewTransitionTypeSet`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn keys(this: &ViewTransitionTypeSet) -> ::js_sys::Iterator<::js_sys::JsString>;
    #[wasm_bindgen(method, js_class = "ViewTransitionTypeSet")]
    #[doc = "The `values()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/ViewTransitionTypeSet/values)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `ViewTransitionTypeSet`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn values(this: &ViewTransitionTypeSet) -> ::js_sys::Iterator<::js_sys::JsString>;
}
