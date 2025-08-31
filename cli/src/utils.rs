use quote::ToTokens;
use prettyplease::unparse;
use ucfirst::ucfirst;
use std::fs::File;
use std::io::Write;

pub fn write_rust_code_to_file(output_path: &str, generated_code: impl ToTokens) {
    let syntax_tree: syn::File = syn::parse2(generated_code.into_token_stream())
        .expect("Failed to parse tokens into syntax tree");
    let formatted_code = unparse(&syntax_tree);

    let mut file = File::create(output_path).expect("Failed to create file");
    file.write_all(formatted_code.as_bytes())
        .expect("Failed to write to file");

    println!("Code généré écrit dans '{}'", output_path);
}

pub fn pascal_case(name: &str) -> String {
    name.split('_').map(ucfirst).collect::<String>()
}