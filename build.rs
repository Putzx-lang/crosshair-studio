use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.svg");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let svg = fs::read_to_string("assets/icon.svg").expect("read app icon SVG");
    let ico = make_ico(&svg);
    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR is set"));
    let ico_path = out_dir.join("crosshair-studio.ico");
    fs::write(&ico_path, ico).expect("write generated app icon");

    let Some(compiler) = find_resource_compiler() else {
        println!(
            "cargo:warning=No rc.exe or Android NDK llvm-rc.exe found; executable icon is omitted"
        );
        return;
    };

    let resource_path = out_dir.join("crosshair-studio.res");
    let script_path = out_dir.join("crosshair-studio.rc");
    let escaped_ico = ico_path.display().to_string().replace('\\', "\\\\");
    fs::write(&script_path, format!("1 ICON \"{escaped_ico}\"\n"))
        .expect("write Windows resource script");

    match Command::new(&compiler)
        .arg("/fo")
        .arg(&resource_path)
        .arg(&script_path)
        .status()
    {
        Ok(status) if status.success() => {
            println!(
                "cargo:rustc-link-arg-bin=crosshair-studio={}",
                resource_path.display()
            );
        }
        Ok(status) => println!(
            "cargo:warning={} failed to compile the executable icon (status {status}); continuing without it",
            compiler.display()
        ),
        Err(error) => println!(
            "cargo:warning=Could not run {} ({error}); continuing without executable icon",
            compiler.display()
        ),
    }
}

fn find_resource_compiler() -> Option<PathBuf> {
    let local_app_data = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    if let Some(sdk) = local_app_data.map(|path| path.join("Android").join("Sdk").join("ndk")) {
        if let Ok(entries) = fs::read_dir(sdk) {
            let mut candidates: Vec<_> = entries
                .flatten()
                .map(|entry| {
                    entry
                        .path()
                        .join("toolchains")
                        .join("llvm")
                        .join("prebuilt")
                        .join("windows-x86_64")
                        .join("bin")
                        .join("llvm-rc.exe")
                })
                .filter(|path| path.is_file())
                .collect();
            candidates.sort();
            if let Some(candidate) = candidates.pop() {
                return Some(candidate);
            }
        }
    }

    let result = Command::new("where.exe").arg("rc.exe").output().ok()?;
    if !result.status.success() {
        return None;
    }
    String::from_utf8_lossy(&result.stdout)
        .lines()
        .next()
        .map(PathBuf::from)
}

fn make_ico(svg: &str) -> Vec<u8> {
    let options = resvg::usvg::Options::default();
    let resolvers = resvg::usvg::Resolvers::default();
    let tree = resvg::usvg::Tree::from_str(svg, &options, &resolvers)
        .expect("assets/icon.svg must be a valid SVG");
    let sizes = [16u32, 24, 32, 48, 64, 128, 256];
    let images: Vec<_> = sizes.iter().map(|size| dib_image(&tree, *size)).collect();

    let header_size = 6 + sizes.len() * 16;
    let mut offset = header_size as u32;
    let mut ico = Vec::with_capacity(header_size + images.iter().map(Vec::len).sum::<usize>());
    push_u16(&mut ico, 0);
    push_u16(&mut ico, 1);
    push_u16(&mut ico, sizes.len() as u16);

    for (size, image) in sizes.iter().zip(&images) {
        ico.push(if *size == 256 { 0 } else { *size as u8 });
        ico.push(if *size == 256 { 0 } else { *size as u8 });
        ico.push(0);
        ico.push(0);
        push_u16(&mut ico, 1);
        push_u16(&mut ico, 32);
        push_u32(&mut ico, image.len() as u32);
        push_u32(&mut ico, offset);
        offset += image.len() as u32;
    }

    for image in images {
        ico.extend_from_slice(&image);
    }
    ico
}

fn dib_image(tree: &resvg::usvg::Tree, size: u32) -> Vec<u8> {
    let mut pixmap = resvg::tiny_skia::Pixmap::new(size, size).expect("valid icon size");
    let svg_size = tree.size();
    let scale = size as f32 / svg_size.width().max(svg_size.height());
    let transform = resvg::tiny_skia::Transform::from_scale(scale, scale).post_translate(
        (size as f32 - svg_size.width() * scale) * 0.5,
        (size as f32 - svg_size.height() * scale) * 0.5,
    );
    resvg::render(tree, transform, &mut pixmap.as_mut());

    let pixels = pixmap.pixels();
    let mut image = Vec::with_capacity(40 + (size * size * 4) as usize + size as usize * 4);
    push_u32(&mut image, 40);
    push_u32(&mut image, size);
    push_u32(&mut image, size * 2);
    push_u16(&mut image, 1);
    push_u16(&mut image, 32);
    push_u32(&mut image, 0);
    push_u32(&mut image, size * size * 4);
    push_u32(&mut image, 0);
    push_u32(&mut image, 0);
    push_u32(&mut image, 0);
    push_u32(&mut image, 0);

    for y in (0..size as usize).rev() {
        for x in 0..size as usize {
            let pixel = pixels[y * size as usize + x];
            let alpha = pixel.alpha();
            let channel = |value: u8| {
                if alpha == 0 {
                    0
                } else {
                    ((value as u16 * 255 / alpha as u16).min(255)) as u8
                }
            };
            image.extend_from_slice(&[
                channel(pixel.blue()),
                channel(pixel.green()),
                channel(pixel.red()),
                alpha,
            ]);
        }
    }

    let mask_row_bytes = ((size + 31) / 32) * 4;
    image.resize(image.len() + (mask_row_bytes * size) as usize, 0);
    image
}

fn push_u16(bytes: &mut Vec<u8>, value: u16) {
    bytes.extend_from_slice(&value.to_le_bytes());
}

fn push_u32(bytes: &mut Vec<u8>, value: u32) {
    bytes.extend_from_slice(&value.to_le_bytes());
}
