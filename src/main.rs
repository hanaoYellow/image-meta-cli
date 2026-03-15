use image;
use walkdir::WalkDir;
use std::env;

struct ImageInfo{
    file_name: String,
    width: u32,
    height: u32,
    file_size: u64,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let dir = &args[1];
    let mut count = 0;

    println!("{:<20} {:<8} {:<8} {}","filename","width","height","filesize(KB)");
    println!("{}","-".repeat(44));

    for entry in WalkDir::new(dir) {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.is_file() {
            let ext = path.extension();
            if ext.is_some() && (ext.unwrap() == "jpg" || ext.unwrap() == "png") {
                let info = get_image_info(path.to_str().unwrap());
                println!("{:<20} {:<8} {:<8} {} KB", info.file_name, info.width, info.height, info.file_size);
                count += 1;
            }
        }
    }

    println!("合計: {} ファイル", count);

}

fn get_image_info(path: &str) -> ImageInfo {

    let file_name = std::path::Path::new(path).file_name();
    let img = image::open(path).unwrap();
    let width = img.width();
    let height = img.height();
    let file_size = std::fs::metadata(path).unwrap().len() / 1024; // Convert to KB

    ImageInfo {
        file_name: file_name.unwrap().to_str().unwrap().to_string(),
        width,
        height,
        file_size,
    }
}