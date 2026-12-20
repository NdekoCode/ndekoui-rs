#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FieldId {
    PoNumber,
    OrderDate,
    Supplier,
    BillTo,
    Currency,
    Total,
    PaymentTerms,
    DeliveryDate,
}

impl FieldId {
    /// The id as the document and the record write it.
    pub fn key(self) -> &'static str {
        match self {
            Self::PoNumber => "po_number",
            Self::OrderDate => "order_date",
            Self::Supplier => "supplier",
            Self::BillTo => "bill_to",
            Self::Currency => "currency",
            Self::Total => "total",
            Self::PaymentTerms => "payment_terms",
            Self::DeliveryDate => "delivery_date",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldType {
    String,
    Date,
    Number,
}

impl FieldType {
    pub fn name(self) -> &'static str {
        match self {
            Self::String => "string",
            Self::Date => "date",
            Self::Number => "number",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExtractField {
    pub id: FieldId,
    pub label: &'static str,
    pub kind: FieldType,
    pub value: &'static str,
    /// How the value is printed on the page, when the document writes it
    /// another way.
    pub printed: &'static str,
    pub page: u8,
    /// Between 0 and 100. Illustrative: the demonstration does not read a
    /// real document.
    pub confidence: u8,
    /// Why a person should look, for a value read with low confidence.
    pub reason: Option<&'static str>,
}

pub const DOCUMENT_NAME: &str = "purchase-order-2291.pdf";

pub static FIELDS: [ExtractField; 8] = [
    ExtractField {
        id: FieldId::PoNumber,
        label: "PO number",
        kind: FieldType::String,
        value: "PO-2291",
        printed: "PO-2291",
        page: 1,
        confidence: 99,
        reason: None,
    },
    ExtractField {
        id: FieldId::OrderDate,
        label: "Order date",
        kind: FieldType::Date,
        value: "2026-03-04",
        printed: "4 March 2026",
        page: 1,
        confidence: 98,
        reason: None,
    },
    ExtractField {
        id: FieldId::Supplier,
        label: "Supplier",
        kind: FieldType::String,
        value: "Harbourline Freight Ltd",
        printed: "Harbourline Freight Ltd",
        page: 1,
        confidence: 97,
        reason: None,
    },
    ExtractField {
        id: FieldId::BillTo,
        label: "Bill to",
        kind: FieldType::String,
        value: "Tallis Studio, 14 Quay Street",
        printed: "Tallis Studio, 14 Quay Street",
        page: 1,
        confidence: 96,
        reason: None,
    },
    ExtractField {
        id: FieldId::Currency,
        label: "Currency",
        kind: FieldType::String,
        value: "EUR",
        printed: "EUR",
        page: 2,
        confidence: 99,
        reason: None,
    },
    ExtractField {
        id: FieldId::Total,
        label: "Total",
        kind: FieldType::Number,
        value: "4860.00",
        printed: "4,860.00",
        page: 2,
        confidence: 98,
        reason: None,
    },
    ExtractField {
        id: FieldId::PaymentTerms,
        label: "Payment terms",
        kind: FieldType::String,
        value: "Net 30",
        printed: "Net 30",
        page: 2,
        confidence: 71,
        reason: Some("A handwritten note beside the printed terms reads Net 45"),
    },
    ExtractField {
        id: FieldId::DeliveryDate,
        label: "Delivery date",
        kind: FieldType::Date,
        value: "2026-03-18",
        printed: "18 March 2026",
        page: 2,
        confidence: 64,
        reason: Some("A stamp covers part of the date"),
    },
];

pub struct LineItem {
    pub name: &'static str,
    pub quantity: u32,
    pub amount: &'static str,
}

pub static LINE_ITEMS: [LineItem; 3] = [
    LineItem {
        name: "Pallet freight, Rotterdam to Lisbon",
        quantity: 12,
        amount: "2,160.00",
    },
    LineItem {
        name: "Customs handling",
        quantity: 30,
        amount: "1,620.00",
    },
    LineItem {
        name: "Cargo insurance",
        quantity: 1,
        amount: "1,080.00",
    },
];

pub fn field_of(id: FieldId) -> &'static ExtractField {
    let found = FIELDS.iter().find(|candidate| candidate.id == id);
    found.unwrap_or(&FIELDS[0])
}

pub fn is_low_confidence(field: &ExtractField) -> bool {
    field.reason.is_some()
}
