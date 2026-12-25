/// Tauri commands exposed to the frontend.
///
/// Every command returns plain data or a `{ code, message }` error. No command
/// accepts SQL, and only paths the user picked through the system dialog are read.
pub mod library;
pub mod playback;
