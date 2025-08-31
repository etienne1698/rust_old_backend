use crate::templates::*;
use crate::utils::write_rust_code_to_file;
use std::{
    fs::{self, File},
    io::Write,
};

pub fn generate_crud_module(name: String, has_lib: bool) {
    let name_plural = name.clone() + "s";

    let mut base_path: String = if has_lib {
        name_plural.clone() + "/"
    } else {
        name_plural.clone() + "/"
    };
    fs::create_dir(base_path.clone()).unwrap();

    if has_lib {
        fs::create_dir(base_path.clone() + "/src").unwrap();

        let mut cargo_file = File::create(base_path.clone() + "Cargo.toml").unwrap();
        cargo_file
            .write_all(
                format!(
                    "
[package]
name = \"module_{name_plural}\"
version = \"0.1.0\"
edition = \"2021\"

[dependencies]
common = {{ path = \"../../common\" }}
models = {{ path = \"../../models\" }}
auth = {{ path = \"../../auth\" }}

axum = {{ workspace = true }}
bcrypt = {{ workspace = true }}
chrono = {{ workspace = true }}
dotenvy = {{ workspace = true }}
http = {{ workspace = true }}
redis = {{ workspace = true }}
sea-orm = {{ workspace = true }}
serde = {{ workspace = true }}
serde_json = {{ workspace = true }}
thiserror = {{ workspace = true }}
tokio = {{ workspace = true }}
tower = {{ workspace = true }}
tower-http = {{ workspace = true }}
utoipa = {{ workspace = true }}
utoipa-axum = {{ workspace = true }}
utoipa-swagger-ui = {{ workspace = true }}
validator = {{ workspace = true }}
"
                )
                .as_bytes(),
            )
            .unwrap();

        let mut gitignore_file = File::create(base_path.clone() + ".gitignore").unwrap();
        gitignore_file
            .write_all(
                format!(
                    "
.vscode

target
"
                )
                .as_bytes(),
            )
            .unwrap();

        base_path = base_path.clone() + "src/";
        write_rust_code_to_file(&(base_path.clone() + "lib.rs"), lib_template(&name));
    } else {
        write_rust_code_to_file(&(base_path.clone() + "mod.rs"), mod_template(&name));
    }

    write_rust_code_to_file(
        &(base_path.clone() + &name_plural.clone() + "_service.rs"),
        service_template(&name),
    );
    write_rust_code_to_file(
        &(base_path.clone() + &name_plural.clone() + "_dto.rs"),
        dto_template(&name),
    );
    write_rust_code_to_file(
        &(base_path.clone() + &name_plural.clone() + "_controller.rs"),
        controller_template(&name),
    );
    write_rust_code_to_file(
        &(base_path.clone() + &name_plural.clone() + "_router.rs"),
        router_template(&name),
    );
}
