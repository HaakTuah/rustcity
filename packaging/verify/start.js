// Launch the embedded WebAssembly module. Rust owns every game system and frame.
const waiting = document.getElementById("loading");
const detail = document.getElementById("detail");
const surface = document.getElementById("town");
const terms = document.getElementById("credits");
function failBoot(error) {
    if (String(error).includes("Using exceptions for control flow")) return;
    console.error("RUSTCITY_BOOT", String(error));
    waiting.hidden = false;
    detail.textContent = "Unable to start. Check that WebGL 2 is available and open the full offline file in a recent desktop browser. " + String(error).slice(0, 200);
}
document.getElementById("open").onclick = () => terms.showModal();
document.addEventListener("keydown", (key) => {
    if (key.code === "F1") {
        key.preventDefault();
        if (terms.open) terms.close();
        else terms.showModal();
    }
});
terms.addEventListener("close", () => surface.focus({preventScroll: true}));
window.addEventListener("error", (event) => failBoot(event.message));
window.addEventListener("unhandledrejection", (event) => failBoot(event.reason));
try {
    const data = document.getElementById("bin");
    const bytes = typeof Uint8Array.fromBase64 === "function"
        ? Uint8Array.fromBase64(data.textContent)
        : Uint8Array.from(atob(data.textContent), (unit) => unit.charCodeAt(0));
    data.remove();
    const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream("gzip"));
    const packed = await new Response(stream).arrayBuffer();
    detail.textContent = "Starting Bevy and loading the settlement…";
    await __wbg_init({module_or_path: packed});
    if (!terms.open) surface.focus({preventScroll: true});
    waiting.hidden = true;
} catch (err) {
    if (String(err).includes("Using exceptions for control flow")) {
        waiting.hidden = true;
        if (!terms.open) surface.focus({preventScroll: true});
    } else {
        failBoot(err);
    }
}
