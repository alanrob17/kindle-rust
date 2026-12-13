mod file_processor;
mod library_manager;

fn main() {
    let file_directory = std::env::current_dir().expect("failed to get current directory");
    let file_name = file_directory.join("Kindle.txt");

    let lines = file_processor::process_text_file(&file_name);

    let lines = library_manager::clean_files(lines);
    let books = library_manager::process_books(&lines);
    let folders = library_manager::process_folders(&lines);

    let delete_folders = library_manager::get_delete_folders(&books, &folders);

    for folder in delete_folders {
        println!("{folder}.sdr");
    }
}
