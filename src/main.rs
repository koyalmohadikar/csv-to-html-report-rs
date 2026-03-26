use chrono::Local;
use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader, BufWriter, Write};

fn generate_html_table_from_csv<R: BufRead, W: Write>(
    reader: R,
    mut writer: W,
    report_name: &str,
    separator: char,
) -> Result<(), Box<dyn Error>> {
    let generate_time = Local::now().format("%d-%b-%Y").to_string();

    // Write HTML header
    writeln!(
        writer,
        "<style>td{{padding:0 .5rem;}} thead {{display: table-header-group; display: table-row-group;}}</style>\
         <h1 style='text-align:center'>{}</h1>\
         <table style='margin-bottom:1rem;page-break-inside:auto; border-collapse: collapse;' border='1'>\
         <tr style='background: grey;color: #fff;'><td>Generate Time</td></tr>\
         <tr><td>{}</td></tr></table>\
         <table style='page-break-inside:auto; border-collapse: collapse;' border='1'>",
        report_name, generate_time
    )?;

    let mut num_of_cols = 0;
    let mut tbody_opened = false;
    let mut row_buf = String::new(); // buffer for each row

    for (i, line_res) in reader.lines().enumerate() {
        let line = line_res?;
        if line.trim().len() < 5 {
            continue; // skip small/empty lines
        }

        if i == 0 {
            writer.write_all(b"<thead>\n")?;
        }
        if i > 0 && !tbody_opened {
            writer.write_all(b"<tbody>\n")?;
            tbody_opened = true;
        }

        row_buf.clear();
        row_buf.push_str(&format!(
            "<tr style='page-break-inside:avoid; page-break-after:auto; {}'>",
            if i == 0 {
                "background: grey;color: #fff;"
            } else {
                ""
            }
        ));

        // Split and filter out empty cells
        let cells: Vec<&str> = line
            .split(separator)
            .map(|c| c.trim())
            // .filter(|c| !c.is_empty())
            .collect();

        if i == 0 {
            num_of_cols = cells.len();
            for cell in &cells {
                let align = if cell.parse::<f64>().is_ok() {
                    "right"
                } else {
                    ""
                };
                row_buf.push_str(&format!("<th align=\"{}\">{} </th>", align, cell));
            }
        } else {
            for cell in cells.iter().take(num_of_cols) {
                let align = if cell.parse::<f64>().is_ok() {
                    "right"
                } else {
                    ""
                };
                row_buf.push_str(&format!("<td align=\"{}\">{} </td>", align, cell));
            }
        }

        row_buf.push_str("</tr>\n");
        writer.write_all(row_buf.as_bytes())?;

        if i == 0 {
            writer.write_all(b"</thead>\n")?;
        }
    }

    if tbody_opened {
        writer.write_all(b"</tbody>\n")?;
    }
    writer.write_all(b"</table>\n")?;

    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} <csv_file_path> <output_html_path>", args[0]);
        std::process::exit(1);
    }
    eprintln!("Usage: {:?} <csv_file_path> <output_html_path>", args);

    let csv_path = &args[1];
    let html_path = &args[2];

    let file = File::open(csv_path)?;
    let reader = BufReader::new(file);

    let output = File::create(html_path)?;
    let writer = BufWriter::new(output);

    generate_html_table_from_csv(reader, writer, "Large CSV Report", ',')?;

    println!("HTML table generated successfully: {}", html_path);
    Ok(())
}
