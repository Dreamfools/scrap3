register_plugin = function (importObject) {
    // make macroquad_js_get_random_buffer() function available to call from rust
    importObject.env.macroquad_js_get_random_buffer = macroquad_js_get_random_buffer;
    importObject.env.macroquad_js_report_panic_occurred = macroquad_js_report_panic_occurred;
}

// register this plugin in miniquad, required to make plugin's functions available from rust
miniquad_add_plugin({register_plugin, version: 1, name: "macroquad_getrandom"});

function macroquad_js_get_random_buffer(length) {
    const myArray = new Uint8Array(length);
    crypto.getRandomValues(myArray);
    return js_object(myArray);
}

let panic_displayed = false;

function macroquad_js_report_panic_occurred(message, panic_str) {
    if (panic_displayed) return
    message = consume_js_object(message)
    panic_str = consume_js_object(panic_str)
    panic_str += "\n\nJS Error stack:\n" + (new Error().stack)
    document.getElementById("glcanvas").style.display = "none";
    document.getElementById("panic").style.display;
    document.getElementById("panic-text").innerText = message;
    document.getElementById("panic-full").innerText = panic_str;
    document.getElementById("gameplay-styles").disabled = true;
    document.getElementById("copy-log").addEventListener("click", function () {
        navigator.clipboard.writeText(panic_str).then(() => {
            alert("Log copied to clipboard");
        }).catch((err) => {
            alert("Failed to copy log to clipboard: " + err);
        })
    })
    panic_displayed = true
}