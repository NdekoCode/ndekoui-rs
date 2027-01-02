use ndekoui_core::number_format::{
    Currency, CurrencySign, Grouping, Notation, NumberFormat, NumberFormatError,
    NumberFormatOptions, NumberLocale, NumberPart, NumberPartKind, NumberStyle, SignDisplay,
};

fn written(locale: NumberLocale, options: NumberFormatOptions, value: f64) -> String {
    let formatter = NumberFormat::new(locale, &options).unwrap();
    formatter.format(value)
}

fn us(options: NumberFormatOptions, value: f64) -> String {
    written(NumberLocale::EnUs, options, value)
}

fn part(kind: NumberPartKind, value: &str) -> NumberPart {
    NumberPart {
        kind,
        value: value.to_string(),
    }
}

const DEFAULT: NumberFormatOptions = NumberFormatOptions::new();

const CHANGE: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Percent,
    sign_display: SignDisplay::ExceptZero,
    minimum_fraction_digits: Some(1),
    maximum_fraction_digits: Some(1),
    ..NumberFormatOptions::new()
};

const WHOLE_DOLLARS: NumberFormatOptions = NumberFormatOptions {
    style: NumberStyle::Currency(Currency::Usd),
    maximum_fraction_digits: Some(0),
    ..NumberFormatOptions::new()
};

#[test]
fn a_decimal_is_grouped_by_thousands() {
    assert_eq!(us(DEFAULT, 1284.0), "1,284");
    assert_eq!(us(DEFAULT, -1197.0), "-1,197");
    assert_eq!(us(DEFAULT, 1_234_567.891), "1,234,567.891");
    assert_eq!(us(DEFAULT, 0.5), "0.5");
}

#[test]
fn zero_keeps_its_sign_and_odd_values_have_words() {
    assert_eq!(us(DEFAULT, 0.0), "0");
    assert_eq!(us(DEFAULT, -0.0), "-0");
    assert_eq!(us(DEFAULT, f64::NAN), "NaN");
    assert_eq!(us(DEFAULT, f64::INFINITY), "∞");
}

#[test]
fn a_change_shows_its_sign_except_at_zero() {
    assert_eq!(us(CHANGE, 0.042), "+4.2%");
    assert_eq!(us(CHANGE, -0.018), "-1.8%");
    assert_eq!(us(CHANGE, 0.0), "0.0%");
    assert_eq!(us(CHANGE, 0.125), "+12.5%");
}

#[test]
fn a_price_rounds_to_whole_dollars() {
    assert_eq!(us(WHOLE_DOLLARS, 54.0), "$54");
    assert_eq!(us(WHOLE_DOLLARS, 1999.5), "$2,000");
    assert_eq!(us(WHOLE_DOLLARS, -18.0), "-$18");
}

#[test]
fn an_accounting_amount_goes_in_brackets() {
    let options = NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Usd),
        currency_sign: CurrencySign::Accounting,
        ..NumberFormatOptions::new()
    };

    assert_eq!(us(options, -42.5), "($42.50)");
}

#[test]
fn a_euro_amount_is_written_for_ireland() {
    let options = NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Eur),
        ..NumberFormatOptions::new()
    };

    let text = written(NumberLocale::EnIe, options, 1299.9);

    assert_eq!(text, "€1,299.90");
}

#[test]
fn a_compact_number_keeps_two_significant_digits() {
    let options = NumberFormatOptions {
        notation: Notation::Compact,
        ..NumberFormatOptions::new()
    };

    assert_eq!(us(options, 1284.0), "1.3K");
    assert_eq!(us(options, 18_400.0), "18K");
    assert_eq!(us(options, 2_500_000.0), "2.5M");
    assert_eq!(us(options, 999_999.0), "1M");
}

#[test]
fn grouping_follows_its_option() {
    let from_two_groups = NumberFormatOptions {
        use_grouping: Grouping::Min2,
        ..NumberFormatOptions::new()
    };
    let without = NumberFormatOptions {
        use_grouping: Grouping::Off,
        ..NumberFormatOptions::new()
    };

    assert_eq!(us(from_two_groups, 1284.0), "1284");
    assert_eq!(us(from_two_groups, 12_840.0), "12,840");
    assert_eq!(us(without, 1_284_567.0), "1284567");
}

#[test]
fn integer_digits_and_signs_follow_their_options() {
    let two_digits = NumberFormatOptions {
        minimum_integer_digits: Some(2),
        ..NumberFormatOptions::new()
    };
    let signed = NumberFormatOptions {
        sign_display: SignDisplay::Always,
        ..NumberFormatOptions::new()
    };

    assert_eq!(us(two_digits, 7.0), "07");
    assert_eq!(us(signed, 3.0), "+3");
    assert_eq!(us(signed, 0.0), "+0");
}

#[test]
fn the_parts_name_each_piece_of_the_text() {
    let options = NumberFormatOptions {
        style: NumberStyle::Currency(Currency::Usd),
        ..NumberFormatOptions::new()
    };
    let formatter = NumberFormat::new(NumberLocale::EnUs, &options).unwrap();

    let parts = formatter.format_to_parts(-1234.5);

    let expected = vec![
        part(NumberPartKind::MinusSign, "-"),
        part(NumberPartKind::Currency, "$"),
        part(NumberPartKind::Integer, "1"),
        part(NumberPartKind::Group, ","),
        part(NumberPartKind::Integer, "234"),
        part(NumberPartKind::Decimal, "."),
        part(NumberPartKind::Fraction, "50"),
    ];
    assert_eq!(parts, expected);
}

#[test]
fn options_that_intl_refuses_are_refused() {
    let crossed = NumberFormatOptions {
        minimum_fraction_digits: Some(3),
        maximum_fraction_digits: Some(1),
        ..NumberFormatOptions::new()
    };

    let result = NumberFormat::new(NumberLocale::EnUs, &crossed);

    let error = result.err();
    let expected = NumberFormatError::MinimumAboveMaximum {
        minimum: 3,
        maximum: 1,
    };
    assert_eq!(error, Some(expected));
}

#[test]
fn a_plain_format_is_the_one_without_options() {
    let options = NumberFormatOptions::new();
    let locale = NumberLocale::EnUs;
    let without_options = NumberFormat::new(locale, &options);
    assert_eq!(without_options, Ok(NumberFormat::plain(locale)));
}
