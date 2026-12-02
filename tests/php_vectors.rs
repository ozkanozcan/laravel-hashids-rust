//! Vectors from the PHP test suite of `hashids/hashids` (the library behind `vinkla/laravel-hashids`,
//! `tests/HashidsTest.php`), so ids made by a PHP application keep working.

use laravel_hashids::{AlphabetError, DEFAULT_ALPHABET, Hashids};

const CUSTOM_ALPHABET: &str = "xzal86grmb4jhysfoqp3we7291kuct5iv0nd";

fn default() -> Hashids {
    Hashids::new("", 0, DEFAULT_ALPHABET).expect("default alphabet is valid")
}

fn custom() -> Hashids {
    Hashids::new("this is my salt", 30, CUSTOM_ALPHABET).expect("custom alphabet is valid")
}

#[test]
fn default_params() {
    let cases: &[(&str, &[u64])] = &[
        ("gY", &[0]),
        ("jR", &[1]),
        ("R8ZN0", &[928_728]),
        ("o2fXhV", &[1, 2, 3]),
        ("jRfMcP", &[1, 0, 0]),
        ("jQcMcW", &[0, 0, 1]),
        ("gYcxcr", &[0, 0, 0]),
        ("gLpmopgO6", &[1_000_000_000_000]),
        ("lEW77X7g527", &[9_007_199_254_740_991]),
        ("BrtltWt2tyt1tvt7tJt2t1tD", &[5; 12]),
        (
            "G6XOnGQgIpcVcXcqZ4B8Q8B9y",
            &[10_000_000_000, 0, 0, 0, 999_999_999_999_999],
        ),
        (
            "5KoLLVL49RLhYkppOplM6piwWNNANny8N",
            &[9_007_199_254_740_991, 9_007_199_254_740_991, 9_007_199_254_740_991],
        ),
        (
            "BPg3Qx5f8VrvQkS16wpmwIgj9Q4Jsr93gqx",
            &[
                1_000_000_001,
                1_000_000_002,
                1_000_000_003,
                1_000_000_004,
                1_000_000_005,
            ],
        ),
        (
            "1wfphpilsMtNumCRFRHXIDSqT2UPcWf1hZi3s7tN",
            &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20],
        ),
    ];

    let hashids = default();
    for (id, numbers) in cases {
        assert_eq!(hashids.encode(numbers), *id, "encode {numbers:?}");
        assert_eq!(hashids.decode(id), *numbers, "decode {id}");
    }
}

#[test]
fn custom_params() {
    let cases: &[(&str, &[u64])] = &[
        ("nej1m3d5a6yn875e7gr9kbwpqol02q", &[0]),
        ("dw1nqdp92yrajvl9v6k3gl5mb0o8ea", &[1]),
        ("onqr0bk58p642wldq14djmw21ygl39", &[928_728]),
        ("18apy3wlqkjvd5h1id7mn5ore2d06b", &[1, 2, 3]),
        ("o60edky1ng3vl9hbfavwr5pa2q8mb9", &[1, 0, 0]),
        ("o60edky1ng3vlqfbfp4wr5pa2q8mb9", &[0, 0, 1]),
        ("qek2a08gpl575efrfd7yomj9dwbr63", &[0, 0, 0]),
        ("m3d5a6yn875rae8y81a94gr9kbwpqo", &[1_000_000_000_000]),
        ("1q3y98ln48w96kpo0wgk314w5mak2d", &[9_007_199_254_740_991]),
        ("op7qrcdc3cgc2c0cbcrcoc5clce4d6", &[5; 12]),
        (
            "5430bd2jo0lxyfkfjfyojej5adqdy4",
            &[10_000_000_000, 0, 0, 0, 999_999_999_999_999],
        ),
        (
            "aa5kow86ano1pt3e1aqm239awkt9pk380w9l3q6",
            &[9_007_199_254_740_991, 9_007_199_254_740_991, 9_007_199_254_740_991],
        ),
        (
            "mmmykr5nuaabgwnohmml6dakt00jmo3ainnpy2mk",
            &[
                1_000_000_001,
                1_000_000_002,
                1_000_000_003,
                1_000_000_004,
                1_000_000_005,
            ],
        ),
        (
            "w1hwinuwt1cbs6xwzafmhdinuotpcosrxaz0fahl",
            &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20],
        ),
    ];

    let hashids = custom();
    for (id, numbers) in cases {
        let encoded = hashids.encode(numbers);

        assert_eq!(encoded, *id, "encode {numbers:?}");
        assert_eq!(hashids.decode(id), *numbers, "decode {id}");
        assert!(encoded.chars().count() >= 30);
    }
}

#[test]
fn hex_with_default_and_custom_params() {
    let default_cases = [
        ("wpVL4j9g", "deadbeef"),
        ("kmP69lB3xv", "abcdef123456"),
        ("47JWg0kv4VU0G2KBO2", "ABCDDD6666DDEEEEEEEEE"),
        ("y42LW46J9luq3Xq9XMly", "507f1f77bcf86cd799439011"),
        ("m1rO8xBQNquXmLvmO65BUO9KQmj", "f00000fddddddeeeee4444444ababab"),
        ("wBlnMA23NLIQDgw7XxErc2mlNyAjpw", "abcdef123456abcdef123456abcdef123456"),
        (
            "VwLAoD9BqlT7xn4ZnBXJFmGZ51ZqrBhqrymEyvYLIP199",
            "f000000000000000000000000000000000000000000000000000f",
        ),
        (
            "nBrz1rYyV0C0XKNXxB54fWN0yNvVjlip7127Jo3ri0Pqw",
            "fffffffffffffffffffffffffffffffffffffffffffffffffffff",
        ),
    ];
    let hashids = default();
    for (id, hex) in default_cases {
        assert_eq!(hashids.encode_hex(hex).as_deref(), Some(id), "encode_hex {hex}");
        assert_eq!(hashids.decode_hex(id), Some(hex.to_lowercase()), "decode_hex {id}");
    }

    let custom_cases = [
        ("0dbq3jwa8p4b3gk6gb8bv21goerm96", "deadbeef"),
        ("190obdnk4j02pajjdande7aqj628mr", "abcdef123456"),
        ("a1nvl5d9m3yo8pj1fqag8p9pqw4dyl", "ABCDDD6666DDEEEEEEEEE"),
        ("1nvlml93k3066oas3l9lr1wn1k67dy", "507f1f77bcf86cd799439011"),
        ("mgyband33ye3c6jj16yq1jayh6krqjbo", "f00000fddddddeeeee4444444ababab"),
        (
            "9mnwgllqg1q2tdo63yya35a9ukgl6bbn6qn8",
            "abcdef123456abcdef123456abcdef123456",
        ),
        (
            "edjrkn9m6o69s0ewnq5lqanqsmk6loayorlohwd963r53e63xmml29",
            "f000000000000000000000000000000000000000000000000000f",
        ),
        (
            "grekpy53r2pjxwyjkl9aw0k3t5la1b8d5r1ex9bgeqmy93eata0eq0",
            "fffffffffffffffffffffffffffffffffffffffffffffffffffff",
        ),
    ];
    let hashids = custom();
    for (id, hex) in custom_cases {
        assert_eq!(hashids.encode_hex(hex).as_deref(), Some(id), "encode_hex {hex}");
        assert_eq!(hashids.decode_hex(id), Some(hex.to_lowercase()), "decode_hex {id}");
    }
}

#[test]
fn big_numbers() {
    let hashids = Hashids::new("this is my salt", 0, DEFAULT_ALPHABET).expect("valid");
    let cases: [(u64, &str); 4] = [
        (2_147_483_647, "ykJWW1g"),
        (4_294_967_295, "j4r6j8Y"),
        (9_223_372_036_854_775_807, "jvNx4BjM5KYjv"),
        (18_446_744_073_709_551_615, "zXVjmzBamYlqX"),
    ];

    for (number, id) in cases {
        assert_eq!(hashids.encode(&[number]), id);
        assert_eq!(hashids.decode(id), vec![number]);
    }
}

#[test]
fn js_hashids_compatible_multibyte_alphabets_and_salts() {
    let vietnamese = "áàãăâeéèêiíìĩoóòõôơuúùũưyýỳđ";
    let cases: [(&str, usize, &str, &[u64], &str); 4] = [
        (
            "",
            0,
            vietnamese,
            &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
            "íóuđáìàúãỳăyâôeyiôuĩ",
        ),
        ("世界", 0, vietnamese, &[9_007_199_254_740_991], "óôòúỳưúoỳééưýy"),
        (
            "",
            0,
            "cCsSfFhHuUiItT01",
            &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10],
            "10h10i00s100t010u110C000F1000H0110I1010",
        ),
        ("", 9, "零0一1二2三3四4五5六6七7七8八9九", &[4231], "5三77九58三九"),
    ];

    for (salt, min_length, alphabet, numbers, id) in cases {
        let hashids = Hashids::new(salt, min_length, alphabet).expect("valid alphabet");

        assert_eq!(hashids.encode(numbers), id);
        assert_eq!(hashids.decode(id), numbers);
    }
}

#[test]
fn min_length_is_honoured_by_padding() {
    let hashids = Hashids::new("this is my salt", 12, DEFAULT_ALPHABET).expect("valid");

    assert_eq!(hashids.encode(&[1]), "DngB0NV05ev1");
    for length in [0, 1, 10, 999, 1000] {
        let hashids = Hashids::new("", length, DEFAULT_ALPHABET).expect("valid");
        let id = hashids.encode(&[1, 2, 3]);

        assert_eq!(hashids.decode(&id), vec![1, 2, 3]);
        assert!(id.chars().count() >= length);
    }
}

#[test]
fn salts_and_alphabets_round_trip() {
    let salts = [
        "",
        "0",
        "   ",
        "this is my salt",
        "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890`~!@#$%^&*()-_=+\\|'\";:/?.>,<{[}]",
        "`~!@#$%^&*()-_=+\\|'\";:/?.>,<{[}]",
        "!áàãăâ eéèê iíìĩ oóòõôơ uúùũư yýỳ đ",
    ];
    for salt in salts {
        let hashids = Hashids::new(salt, 0, DEFAULT_ALPHABET).expect("valid");

        assert_eq!(
            hashids.decode(&hashids.encode(&[1, 2, 3])),
            vec![1, 2, 3],
            "salt {salt:?}"
        );
    }

    let alphabets = [
        "cCsSfFhHuUiItT01",
        "abdegjklCFHISTUc",
        "abdegjklmnopqrSF",
        "abdegjklmnopqrvwxyzABDEGJKLMNOPQRVWXYZ1234567890",
        "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890`~!@#$%^&*()-_=+\\|'\";:/?.>,<{[}]",
        "`~!@#$%^&*()-_=+\\|'\";:/?.>,<{[}]",
        "áàãăâeéèêiíìĩoóòõôơuúùũưyýỳđ",
    ];
    for alphabet in alphabets {
        let hashids = Hashids::new("", 0, alphabet).expect("valid");

        assert_eq!(
            hashids.decode(&hashids.encode(&[1, 2, 3])),
            vec![1, 2, 3],
            "alphabet {alphabet}"
        );
    }
}

#[test]
fn bad_input_gives_empty_results() {
    let hashids = default();

    assert_eq!(hashids.encode(&[]), "");
    assert!(hashids.decode("").is_empty());
    assert!(hashids.decode("f").is_empty());
    assert_eq!(hashids.encode_hex("z"), None);
    assert_eq!(hashids.encode_hex(""), None);
    assert_eq!(hashids.decode_hex("f"), None);
}

#[test]
fn tampered_and_foreign_ids_do_not_decode() {
    let salted = Hashids::new("this is my salt", 0, DEFAULT_ALPHABET).expect("valid");
    let other = Hashids::new("another salt", 0, DEFAULT_ALPHABET).expect("valid");
    let id = salted.encode(&[12345]);

    assert!(other.decode(&id).is_empty());
    assert!(salted.decode(&format!("{id}x")).is_empty());
    assert!(salted.decode("not an id").is_empty());
    // Numbers that do not fit in a `u64` are refused instead of wrapping.
    assert!(default().decode("ZZZZZZZZZZZZZZZZZZZZZZZZZ").is_empty());
}

#[test]
fn alphabets_are_validated() {
    assert_eq!(Hashids::new("", 0, "1234567890").unwrap_err(), AlphabetError::TooShort);
    assert_eq!(
        Hashids::new("", 0, "a cdefghijklmnopqrstuvwxyz").unwrap_err(),
        AlphabetError::HasSpace
    );
    // Repeated characters do not count twice.
    assert_eq!(
        Hashids::new("", 0, "abcdefgabcdefgabcdefg").unwrap_err(),
        AlphabetError::TooShort
    );
}

#[test]
fn debug_output_never_shows_the_salt_or_alphabet() {
    let hashids = Hashids::new("super secret salt", 0, CUSTOM_ALPHABET).expect("valid");
    let output = format!("{hashids:?}");

    assert!(!output.contains("super secret salt"));
    assert!(!output.contains(CUSTOM_ALPHABET));
}
