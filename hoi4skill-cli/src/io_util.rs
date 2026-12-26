use crate::*;
use std::io::{self, Read, Write};
use zip::ZipArchive;

pub(crate) fn write_or_print(text: &str, output: Option<&str>) -> EngineResult<()> {
    if let Some(path) = output {
        let path = normalize_path(path)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
        fs::write(&path, text).map_err(|e| format!("write {}: {e}", path.display()))?;
        println!("{}", path.display());
    } else {
        print!("{text}");
        io::stdout().flush().map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub(crate) fn read_text_document(path: &Path) -> EngineResult<String> {
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if extension == "docx" {
        return read_docx_text(path);
    }
    if matches!(extension.as_str(), "xlsx" | "xls" | "xlsm" | "xlsb" | "ods") {
        return try_read_spreadsheet_text(path);
    }
    try_read_utf8_lossy(path)
}

pub(crate) fn read_docx_text(path: &Path) -> EngineResult<String> {
    let file = fs::File::open(path).map_err(|e| format!("open docx {}: {e}", path.display()))?;
    let mut archive =
        ZipArchive::new(file).map_err(|e| format!("open docx {} as zip: {e}", path.display()))?;
    let mut document = archive
        .by_name("word/document.xml")
        .map_err(|e| format!("read word/document.xml from {}: {e}", path.display()))?;
    let mut xml = String::new();
    document
        .read_to_string(&mut xml)
        .map_err(|e| format!("read docx xml {}: {e}", path.display()))?;
    Ok(extract_docx_document_text(&xml))
}
