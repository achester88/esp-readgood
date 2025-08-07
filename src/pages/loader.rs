use std::collections::HashMap;
use std::fs::{read_dir, File, create_dir_all};
use std::io::{Read, Seek, Write};

pub struct ReadData {
    books: HashMap<String, usize>
}

pub struct Loader {
    metadata: ReadData
}

impl Loader {
    pub fn new() -> Self {

        let mut data: ReadData;
        
        let mut file = File::create("/sdcard/test.txt").unwrap();

        file.write_all(b"testy").expect("Write failed");

        //file.seek(std::io::SeekFrom::Start(0)).expect("Seek failed");

            match File::open("/sdcard/data.txt") {
                Ok(mut file) => {
                    let mut file_content = String::new();

                    file.read_to_string(&mut file_content).expect("Read failed");

                    data = Loader::deserializer(&file_content); 

                },
                Err(_) => {
                    let mut file = File::create("/sdcard/data.txt").unwrap();

                    file.write_all(b"").expect("Write failed");

                    let _ = create_dir_all("/sdcard/books").unwrap();

                    data = ReadData {
                        books: HashMap::new()
                    };
                }
            };

        for entry in read_dir("/sdcard/books").unwrap() {

            let path = entry.unwrap().path();
            let next_path = path.display().to_string();
            let parts: Vec<&str> = next_path.split("/").collect();
            let name = parts[parts.len() - 1];

            if !data.books.contains_key(name) {
                data.books.insert(name.to_string(), 0);
            }
        }

        Loader {
            metadata: data
        }

    }

    pub fn serializer(data: ReadData) -> String {
        let mut out = vec![];

        for (title, word) in data.books {
            let mut line = vec![];

            line.push(title);
            line.push(word.to_string());

            out.push(line.join(" "));
        }

        return out.join("\n");
    }

    pub fn deserializer(content: &str) -> ReadData {
        let mut book: HashMap<String, usize> = HashMap::new();

        for line in content.lines() {
            let parts: Vec<&str> = line.split_whitespace().collect();
            let word = match parts[1].parse::<usize>() {
                Ok(s) => s,
                Err(_) => 0, //Add Proper Error Handling
            };

            book.insert(parts[0].to_string(), word);
        }

        return ReadData {
            books: book
        }
    }

    pub fn get_titles(&self) -> Vec<String> {
        return self.metadata.books.keys().cloned().collect();
    }
}
