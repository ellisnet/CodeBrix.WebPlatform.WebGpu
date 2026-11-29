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
        extends = "AbortController",
        extends = "::js_sys::Object",
        js_name = "TaskController",
        typescript_type = "TaskController"
    )]
    #[derive(Debug, Clone, PartialEq, Eq)]
    #[doc = "The `TaskController` class."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/TaskController)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `TaskController`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub type TaskController;
    #[wasm_bindgen(catch, constructor, js_class = "TaskController")]
    #[doc = "The `new TaskController(..)` constructor, creating a new instance of `TaskController`."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/TaskController/TaskController)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `TaskController`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn new() -> Result<TaskController, JsValue>;
    #[cfg(feature = "TaskControllerInit")]
    #[wasm_bindgen(catch, constructor, js_class = "TaskController")]
    #[doc = "The `new TaskController(..)` constructor, creating a new instance of `TaskController`."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/TaskController/TaskController)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `TaskController`, `TaskControllerInit`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn new_with_init(init: &TaskControllerInit) -> Result<TaskController, JsValue>;
    #[cfg(feature = "TaskPriority")]
    #[wasm_bindgen(catch, method, js_class = "TaskController", js_name = "setPriority")]
    #[doc = "The `setPriority()` method."]
    #[doc = ""]
    #[doc = "[MDN Documentation](https://developer.mozilla.org/en-US/docs/Web/API/TaskController/setPriority)"]
    #[doc = ""]
    #[doc = "*This API requires the following crate features to be activated: `TaskController`, `TaskPriority`*"]
    #[doc = ""]
    #[doc = "*This API is unstable and requires `--cfg=web_sys_unstable_apis` to be activated, as"]
    #[doc = "[described in the `wasm-bindgen` guide](https://wasm-bindgen.github.io/wasm-bindgen/web-sys/unstable-apis.html)*"]
    pub fn set_priority(this: &TaskController, priority: TaskPriority) -> Result<(), JsValue>;
}
