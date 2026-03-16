use clipboard::ClipboardContext;
use clipboard::ClipboardProvider;

pub fn copy_to_clipboard(text_to_copy: String) {
    let mut clipboard: ClipboardContext = ClipboardProvider::new().unwrap();
        
    // Copy text to the clipboard
    clipboard.set_contents(text_to_copy).unwrap();
}