use lib_json_schema::json_schema;

fn main() {
    let test = json_schema!({
        a: number,
        b: bool,
        c: {
            x: [number, string, null],
            y: [3; {w: null}],
            z: [<string>]
        },
        d?: string,
        e: union {
            number,
            string
        },
        f: string,
        h: implied {
            kind: adjacent,
            path: f,
            rules {
                "a" => number,
                "b" => string,
                "c" => null
            }
        },
        i: implied {
            kind: internal,
            path: t,
            complete = false,
            rules {
                "a" => {t: string, e: number},
                "b" => {t: string, e: string}
            }
        },
        j: implied {
            kind: external
            rules {
                "a" => {e: string},
                "b" => {e: number}
            }
        },
        k: implied {
            kind: root,
            path: c/x/1,
            rules: {
                "a" => null,
                "b" => unknown
            }
        }
    });
}

// 1) Internal and external kinds both only accept
//      object rules
// 2) External cannot take a path as object
// 3) Adjacent and Internal (and root) may have arbitrary
//      paths, as long as they exist in the schema.
// 4) The .rules section is optional for both External
//      and Adjacent.
// 5) Internal has a .complete flag.
//      If true, any unknown fields merged into the new
//      schema become Optional<...>.
//      Otherwise, unknown fields from the _first_ merge
//      do not become Optional<...>
// 6) Adjacent may not recurse into itself
// 7) Root is a special variant of Adjacent, adhering to
//      all the same rules, but which starts from the
//      root object.
// 8) Path are written as a/b/0/*/c, where
//      i) letters denote identifiers.
//      ii) numbers denote indexes.
//      iii) * denotes wildcard indexes.
//
//      Wildcard indexes are required for all arrays
//      of homogeneous type,
//      i.e. all except for FixedArray