use memmap2::Mmap;
use same_file::Handle;
use std::fs::{File, write};
use std::io::{
    BufRead, BufReader, BufWriter, Cursor, Error, ErrorKind, Read, Seek, SeekFrom, Write,
};
use std::path::Path;
use std::{assert_eq, fs, print, println};
use std::{io, writeln};
use tempfile::{NamedTempFile, tempdir};

fn read_a_whole_file_into_a_string() -> io::Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("config.toml");
    fs::write(&path, "name = \"cookbook\"\nedition = 2021\n")?;

    // One call: open, read, close.
    let contents = fs::read_to_string(&path)?;
    assert!(contents.contains("cookbook"));
    println!("{contents}");

    Ok(())
}

fn write_a_string_to_a_file() -> io::Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("report.txt");

    let _ = fs::write(&path, "build ok\n");

    let _ = fs::write(&path, "build ok\nemitted 12 warnings\n");

    let back = fs::read_to_string(&path)?;
    println!("{back}");
    Ok(())
}

fn read_lines_of_strings_from_a_file() -> Result<(), Error> {
    let path = "lines.txt";

    let mut output = File::create(path)?;
    write!(output, "Rust\n❤\nFun")?;

    let input = File::open(path)?;
    let buffered = BufReader::new(input);

    for line in buffered.lines() {
        println!("{}", line?);
    }

    Ok(())
}

fn rename_or_atomically_replace_file() -> io::Result<()> {
    let dir = tempdir()?;
    let final_path = dir.path().join("config.toml");
    let staging = dir.path().join("config.tomo.new");

    // Write the new contents to a sibling path first...
    fs::write(&staging, "version = 2\n")?;

    fs::rename(&staging, &final_path)?;
    assert_eq!(fs::read_to_string(&final_path)?, "version = 2\n");
    assert!(!staging.exists());
    Ok(())
}

fn create_temporary_file() -> std::io::Result<()> {
    let mut file = NamedTempFile::new()?;
    writeln!(file, "scratch data")?;

    file.seek(SeekFrom::Start((0)))?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    assert_eq!(contents, "scratch data\n");
    Ok(())
}

fn avoid_writing_and_reading_from_a_same_file() -> Result<(), Error> {
    // Create a test file
    let mut file = File::create("new.txt")?;
    writeln!(file, "test content")?;

    let path_to_read = Path::new("new.txt");

    let stdout_handle = Handle::stdout()?;
    let handle = Handle::from_path(path_to_read)?;

    if stdout_handle == handle {
        return Err(Error::new(
            ErrorKind::Other,
            "You are reading and writing to the same file",
        ));
    } else {
        let file = File::open(&path_to_read)?;
        let file = BufReader::new(file);
        for (num, line) in file.lines().enumerate() {
            println!("{}: {}", num, line?.to_uppercase());
        }
    }
    Ok(())
}

fn access_file_randomly_using_memory_map() -> Result<(), Error> {
    write!(
        File::create("content.txt")?,
        "My hovercraft is full of eals!"
    )?;

    let file = File::open("content.txt")?;

    let map = unsafe { Mmap::map(&file)? };
    let random_indexs = [0, 1, 2, 19, 22, 10, 11, 29];
    assert_eq!(&map[3..13], b"hovercraft");
    let random_bytes: Vec<u8> = random_indexs.iter().map(|&idx| map[idx]).collect();
    assert_eq!(&random_bytes[..], b"My loaf!");
    Ok(())
}

fn read_file_line_by_line_with_bufreader() -> io::Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("large.txt");
    println!("dir: {:#?}, path: {:#?}", dir, path);

    let mut file = File::create(&path)?;
    writeln!(file, "line one")?;
    writeln!(file, "line two")?;
    writeln!(file, "line three")?;

    // BufReader wraps the File and adds an internal 8 KB buffer.
    let reader = BufReader::new(File::open(&path)?);
    for line in reader.lines() {
        println!("{}", line?);
    }

    Ok(())
}

fn write_to_file_with_bufwriter() -> io::Result<()> {
    let dir = tempdir()?;
    let path = dir.path().join("report.txt");

    let file = File::create(&path)?;
    let mut writer = BufWriter::new(file);

    writeln!(writer, "line one")?;
    writeln!(writer, "line two")?;
    writeln!(writer, "line three")?;

    writer.flush()?;
    Ok(())
}

fn read_line_from_stdin() -> io::Result<()> {
    let stdin = io::stdin();
    let mut line = String::new();

    // lock() gives exclusive BufRead access to stdin.
    stdin.lock().read_line(&mut line)?;
    print!("you typed: {}", line.trim_end());
    Ok(())
}

fn use_cursor_as_in_memory_buffer() -> io::Result<()> {
    let mut buf = Cursor::new(Vec::<u8>::new());

    // Write into the buffer exactly as you would a File.
    write!(buf, "hello,  ")?;
    write!(buf, "world!")?;

    // Rewind to the start before reading back.
    buf.set_position(0);
    let mut out = String::new();
    buf.read_to_string(&mut out)?;

    assert_eq!(out, "hello,  world");
    println!("{out}");
    Ok(())
}

fn main() {
    let _ = read_a_whole_file_into_a_string();
    let _ = write_a_string_to_a_file();
    let _ = read_lines_of_strings_from_a_file();
    let _ = rename_or_atomically_replace_file();
    let _ = create_temporary_file();
    let _ = avoid_writing_and_reading_from_a_same_file();
    let _ = access_file_randomly_using_memory_map();
    let _ = read_file_line_by_line_with_bufreader();
    let _ = write_to_file_with_bufwriter();
    let _ = read_line_from_stdin();
    let _ = use_cursor_as_in_memory_buffer();
}
