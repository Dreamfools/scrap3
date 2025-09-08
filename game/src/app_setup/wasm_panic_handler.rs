use sapp_jsutils::JsObject;

unsafe extern "C" {
    fn macroquad_js_report_panic_occurred(message: JsObject, panic_str: JsObject);
}

pub fn show_panic_message(message: &str, panic_str: &str) {
    let msg = JsObject::string(message);
    let panic_str = JsObject::string(panic_str);

    unsafe { macroquad_js_report_panic_occurred(msg, panic_str) }
}
