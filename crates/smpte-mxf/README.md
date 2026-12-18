# smpte-mxf

Reads the file structure of MXF files (SMPTE ST 377-1): partition packs,
the primer pack, the random index pack and KLV fill items, and finds the
header and footer partitions.

| Item | ST 377-1:2011 |
|---|---|
| `PartitionPack`, `PartitionKind`, `PartitionStatus` | §6.2.3, §7.1 (Tables 4 and 5) |
| `PrimerPack` | §9.2 (Tables 13–15) |
| `RandomIndexPack`, `RipEntry` | §12 (Tables 29 and 30) |
| `is_fill_item`, `is_fill_key` | §6.3.3 |
| `seek_header_partition` | §6.5 (run-in) |
| `seek_footer_partition` | §7.1, §12.2 |

Header metadata itself (the sets after the primer pack) is turned into RegXML
by the `regxml` crate.

This crate is part of [regxmllib-rs](https://github.com/jpwesselink/regxmllib-rs),
a Rust port of [sandflow/regxmllib](https://github.com/sandflow/regxmllib) by
Pierre-Anthony Lemieux. API documentation is on
[docs.rs](https://docs.rs/smpte-mxf).

## Example

Read the header partition pack and the primer pack of a file:

```rust,no_run
use std::fs::File;
use std::io::BufReader;
use smpte_klv::KlvStream;
use smpte_mxf::{is_fill_item, seek_header_partition, PartitionKind, PartitionPack, PrimerPack};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut file = BufReader::new(File::open("video.mxf")?);
    seek_header_partition(&mut file)?;

    let mut klv = KlvStream::new(&mut file);
    let triplet = klv.read_triplet()?.expect("a partition pack");
    let pack = PartitionPack::from_triplet(&triplet)?.expect("a partition pack");
    assert_eq!(pack.kind, PartitionKind::Header);
    println!("MXF {}.{}, KAG {}", pack.major_version, pack.minor_version, pack.kag_size);

    // The primer pack comes next, after any fill item.
    while let Some(triplet) = klv.read_triplet()? {
        if is_fill_item(&triplet) {
            continue;
        }
        let primer = PrimerPack::from_triplet(&triplet)?.expect("a primer pack");
        println!("{} local tags", primer.local_tag_register.len());
        break;
    }
    Ok(())
}
```

## Licence

MIT. Third-party material and its licences are listed in
[THIRD-PARTY-NOTICES](https://github.com/jpwesselink/regxmllib-rs/blob/main/THIRD-PARTY-NOTICES).
