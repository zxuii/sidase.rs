# sidase.rs

Secara konseptual, sidase.rs (atau Simple Database) ini gunanya sebagai 'database' yang bisa langsung dengan gampang mengambil data dan menyimpan data di dalam bahasa pemrograman secara langsung. dengan cara yang sangat sederhana juga. aku membuat sebuah struct bernama `Database` yang berisi `path` bertipa `String` lalu sebuah `data` bertipe `T` yang mengimplementasi trait `Serialize` + `Deserialize` dari serde. method yang ada didalamnya cuma 2, yaitu `new` dan juga `save`. method `save` disini juga sangat sederhana karena hanya menyimpan data menjadi file binary ke `path` yang ditentukan sebelumnya menggunakan bantuan crate `bincode`.

Lalu, bagaimana cara mengupdate data dan membacanya? sederhananya tinggal menggunakan fungsi `read_data` yang tugasnya juga sepele, membaca file dari `path` yang ditentukan dan mengembalikan ke tipe data asal yang ditentukan.  

## Contoh penggunaan

Ini adalah contoh penggunaan apabila ingin menyimpan sebuah data ke file binary.

```rust
#[derive(Serialize, Deserialize, Debug)]
struct Data {
    orangs: Vec<Orang>,
    kelas: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct Orang {
    nama: String,
    umur: u16,
}

const PATH: &str = "data.bin";

fn main() -> SiResult<()> {
    let data = Data { // buat data awalan
        orangs: vec![Orang {
            nama: "John".to_string(),
            umur: 20,
        }],
        kelas: "10-A RPL".to_string(),
    };

    let database = Database::new(Some(PATH.to_string()), data); // inisialisasi struct Database

    database.save()?; // simpan
}
```

Dan dibawah ini, contoh bagaimana cara untuk mengupdate isi dari databasenya.

```rust
#[derive(Serialize, Deserialize, Debug)]
struct Data {
    orangs: Vec<Orang>,
    kelas: String,
}

#[derive(Serialize, Deserialize, Debug)]
struct Orang {
    nama: String,
    umur: u16,
}

const PATH: &str = "data.bin";

fn main() -> SiResult<()> {
    let data: Data = read_data(PATH.to_string())?; // baca data dari path

    println!("data saat ini: {:?}", data);

    let mut database = Database::new(Some(PATH.to_string()), data); // inisialisasi struct Database
    
    database.data.orangs.push(Orang { // tambah orang
        nama: "Alice".to_string(),
        umur: 24,
    });

    database.save()?; // simpan

    let data_baru: Data = read_data(PATH.to_string())?; // cek database barunya

    println!("data yang baru: {:?}", data_baru);
    
    Ok(())
}
```

## Status

Proyek kecil ini murni karena rasa penasaran dan experiment saya saja karena penasaran, kenapa sih kita butuh database SQL atau non-SQL dan sebagainya... hal hal seperti itu lah, karena aku orangnya ga pernah nyentuh backend developer dan pengalaman sebagai frontend developerku setipis tissue dengan hanya buat portofiolio kecil kecilan dari react wkwk...

Dan ini tidak untuk digunakan secara production sih, soalnya ingat: ini hanyalah proyek asal jadi yang Just WorksTM

## Just Works

Yep, tak bosan bosan dengan Just WorksTM