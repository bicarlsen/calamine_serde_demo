use calamine::Reader;

static XLSX_FILE: &str = "./serde_data.xlsx";
static ODS_FILE: &str = "./serde_data.ods";

fn main() {
    ods();
    xlsx();
}

fn ods() {
    let mut workbook: calamine::Ods<_> =
        calamine::open_workbook(ODS_FILE).expect("Cannot open file");
    let (_, sheet) = &workbook.worksheets()[0];

    for (row, col, cell) in sheet.used_cells() {
        // dbg!(row, col, cell);
        let ser_data = serde_json::to_value(cell.clone()).expect("can not serialize data");
        // dbg!(&ser_data);
        let de_data =
            serde_json::from_value::<calamine::Data>(ser_data).expect("can not deserialize data");

        assert_eq!(*cell, de_data, "at ({row}, {col})");
    }
}

fn xlsx() {
    let mut workbook: calamine::Xlsx<_> =
        calamine::open_workbook(XLSX_FILE).expect("Cannot open file");
    let (_, sheet) = &workbook.worksheets()[0];

    for (row, col, cell) in sheet.used_cells() {
        // dbg!(row, col, cell);
        let ser_data = serde_json::to_value(cell.clone()).expect("can not serialize data");
        // dbg!(&ser_data);
        let de_data =
            serde_json::from_value::<calamine::Data>(ser_data).expect("can not deserialize data");

        assert_eq!(*cell, de_data, "at ({row}, {col})");
    }
}
