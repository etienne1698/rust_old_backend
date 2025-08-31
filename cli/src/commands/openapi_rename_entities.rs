use regex::Regex;
use std::fs;
use std::path::Path;

use crate::utils::pascal_case;

fn process_directory(dir: &str) -> std::io::Result<()> {
    let path = Path::new(dir);

    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let file_path = entry.path();

        // Ignore les dossiers et le fichier "prelude.rs"
        if file_path.is_dir() {
            process_directory(file_path.to_str().unwrap()).unwrap();
            continue;
        }

        // Vérifie si c'est un fichier Rust
        if let Some(ext) = file_path.extension() {
            if ext == "rs" {
                process_file(&file_path)?;
            }
        }
    }

    Ok(())
}

fn process_file(file_path: &Path) -> std::io::Result<()> {
    let mut file_name = pascal_case(&file_path.file_stem().unwrap().to_string_lossy());
    file_name = file_name + "Model";
    let content = fs::read_to_string(file_path)?;

    let schema_regex = Regex::new(r"(?m)^\s*#\[schema\(as\s*=\s*").unwrap();
    if schema_regex.is_match(&content) {
        return Ok(());
    }

    let model_regex = Regex::new(r"(?m)^\s*pub\s+struct\s+Model\s*\{").unwrap();
    let schema_attribute = format!("#[schema(as = {})]\n", file_name);

    let modified_content = model_regex.replace_all(&content, |caps: &regex::Captures| {
        format!("{}\n{}", schema_attribute, &caps[0])
    });

    fs::write(file_path, modified_content.to_string())?;

    Ok(())
}

pub fn process() {
    if let Err(e) = process_directory("./") {
        eprintln!("Erreur : {}", e);
    }
}
