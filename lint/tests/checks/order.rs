use ast_grep_language::{LanguageExt, SupportLang};
use oml::checks::order;
use oml::lang::{ParsedFile, find};
use std::path::PathBuf;

/// The lines `file-order` reports in `source`.
fn lines(lang: SupportLang, source: &str) -> Vec<usize> {
    let file = ParsedFile {
        path: PathBuf::from("t"),
        language: find(lang).unwrap(),
        source: source.to_string(),
    };
    let root = lang.ast_grep(source);

    order::check(&file, &root)
        .into_iter()
        .map(|f| f.line)
        .collect()
}

#[test]
fn a_public_member_after_a_private_one_is_found_in_each_language() {
    let cases = [
        (
            SupportLang::Python,
            "def _a():\n    pass\n\ndef b():\n    pass\n",
        ),
        (
            SupportLang::Python,
            "class K:\n    def _a(self):\n        pass\n\n    def b(self):\n        pass\n",
        ),
        (SupportLang::Go, "package p\n\nfunc a() {}\n\nfunc B() {}\n"),
        (SupportLang::Rust, "fn a() {}\n\npub fn b() {}\n"),
        (
            SupportLang::Rust,
            "impl S {\n    fn a(&self) {}\n    pub fn b(&self) {}\n}\n",
        ),
        (
            SupportLang::Java,
            "class K {\n  private void a() {}\n  public void b() {}\n}\n",
        ),
        (
            SupportLang::Java,
            "enum E {\n  A;\n  private void a() {}\n  public void b() {}\n}\n",
        ),
        (SupportLang::Kotlin, "private fun a() {}\n\nfun b() {}\n"),
        (
            SupportLang::Kotlin,
            "class K {\n  private fun a() {}\n  fun b() {}\n}\n",
        ),
        (
            SupportLang::TypeScript,
            "class K {\n  private a() {}\n  b() {}\n}\n",
        ),
        (
            SupportLang::JavaScript,
            "class K {\n  #a() {}\n  b() {}\n}\n",
        ),
        (
            SupportLang::Cpp,
            "class K {\n  void a();\npublic:\n  void b();\n};\n",
        ),
        (
            SupportLang::Cpp,
            "struct K {\nprivate:\n  char *a(int x);\npublic:\n  void b();\n};\n",
        ),
    ];

    for (lang, source) in cases {
        assert_eq!(lines(lang, source).len(), 1, "{lang:?}: {source}");
    }
}

#[test]
fn a_constant_after_a_function_is_found() {
    let cases = [
        (SupportLang::Python, "def f():\n    pass\n\nMAX = 3\n"),
        (
            SupportLang::Go,
            "package p\n\nfunc F() {}\n\nconst Max = 3\n",
        ),
        (SupportLang::Rust, "fn f() {}\n\nconst MAX: i32 = 3;\n"),
        (SupportLang::Kotlin, "fun f() {}\n\nconst val MAX = 3\n"),
        (SupportLang::C, "void f(void) {}\n\n#define MAX 3\n"),
        (
            SupportLang::C,
            "#ifndef H\n#define H\nvoid f(void) {}\nconst int MAX = 3;\n#endif\n",
        ),
        (
            SupportLang::Cpp,
            "extern \"C\" {\nvoid f(void) {}\nconst int MAX = 3;\n}\n",
        ),
        (
            SupportLang::Cpp,
            "template <class T> void f() {}\n\nconst int MAX = 3;\n",
        ),
        (
            SupportLang::C,
            "void f(void) {}\n\nstatic const int MAX = 3;\n",
        ),
        (
            SupportLang::Cpp,
            "namespace n {\nvoid f() {}\n\nconstexpr int MAX = 3;\n}\n",
        ),
    ];

    for (lang, source) in cases {
        assert_eq!(lines(lang, source).len(), 1, "{lang:?}: {source}");
    }
}

#[test]
fn a_go_constant_or_var_after_a_type_is_found_unless_it_is_of_that_type() {
    let late = [
        "package p\n\ntype K struct{}\n\nvar (\n\tErrA = errors.New(\"a\")\n)\n",
        "package p\n\ntype K struct{}\n\nconst max = 3\n",
        "package p\n\nfunc F() {}\n\nvar x = 1\n",
        "package p\n\ntype K struct{}\n\nvar def *K\n",
    ];
    let clean = [
        "package p\n\nvar ErrA = errors.New(\"a\")\n\ntype K struct{}\n",
        "package p\n\ntype K int\n\nconst (\n\tA K = iota\n\tB\n)\n",
        "package p\n\ntype K struct{}\n\nvar _ Handler = (*K)(nil)\n",
    ];

    for source in late {
        assert_eq!(lines(SupportLang::Go, source).len(), 1, "{source}");
    }
    for source in clean {
        assert!(lines(SupportLang::Go, source).is_empty(), "{source}");
    }
}

#[test]
fn a_global_goes_below_the_constants_and_above_the_code() {
    let late = [
        (SupportLang::Python, "def f():\n    pass\n\ncache = {}\n"),
        (SupportLang::Python, "cache = {}\nMAX = 3\n"),
        (SupportLang::Python, "class K:\n    pass\n\nMAX = 3\n"),
        (SupportLang::Go, "package p\n\nvar x = 1\n\nconst Max = 3\n"),
        (SupportLang::C, "void f(void) {}\n\nstatic int count;\n"),
        (SupportLang::Cpp, "int count = 0;\nconst int MAX = 3;\n"),
        (
            SupportLang::Rust,
            "struct K;\n\nstatic mut COUNT: i32 = 0;\n",
        ),
        (SupportLang::Kotlin, "fun f() {}\n\nvar count = 0\n"),
        (
            SupportLang::JavaScript,
            "function f() {}\n\nlet count = 0;\n",
        ),
        (
            SupportLang::TypeScript,
            "export let count = 0;\nexport const MAX = 3;\n",
        ),
    ];
    let clean = [
        (
            SupportLang::Python,
            "MAX = 3\ncache = {}\n\ndef f():\n    pass\n",
        ),
        (SupportLang::Python, "class K:\n    pass\n\ndefault = K()\n"),
        (
            SupportLang::C,
            "struct k { int a; };\n\nstatic struct k one;\nextern int other;\n",
        ),
        (
            SupportLang::Rust,
            "enum K { A }\n\nconst ALL: [K; 1] = [K::A];\n",
        ),
        (
            SupportLang::Kotlin,
            "val max = 3\nvar count = 0\n\nfun f() {}\n",
        ),
        (
            SupportLang::JavaScript,
            "const a = 1;\nconst f = () => a;\nconst g = wrap(f);\n",
        ),
    ];

    for (lang, source) in late {
        assert_eq!(lines(lang, source).len(), 1, "{lang:?}: {source}");
    }
    for (lang, source) in clean {
        assert!(lines(lang, source).is_empty(), "{lang:?}: {source}");
    }
}

#[test]
fn an_attribute_after_a_method_is_found() {
    let cases = [
        (
            SupportLang::Java,
            "class K {\n  void a() {}\n  private int x;\n}\n",
        ),
        (
            SupportLang::Kotlin,
            "class K {\n  fun a() {}\n  val x = 1\n}\n",
        ),
        (
            SupportLang::TypeScript,
            "class K {\n  a() {}\n  private x = 1;\n}\n",
        ),
        (
            SupportLang::JavaScript,
            "class K {\n  a() {}\n  x = 1;\n}\n",
        ),
        (
            SupportLang::Cpp,
            "class K {\npublic:\n  void a();\nprivate:\n  int x_;\n};\n",
        ),
        (
            SupportLang::Cpp,
            "struct K {\n  void a() {}\n  int x;\n};\n",
        ),
    ];

    for (lang, source) in cases {
        assert_eq!(lines(lang, source).len(), 1, "{lang:?}: {source}");
    }
}

#[test]
fn public_first_and_constants_first_is_clean() {
    let cases = [
        (
            SupportLang::Python,
            "MAX = 3\n\ndef b():\n    pass\n\ndef _a():\n    pass\n",
        ),
        (
            SupportLang::Go,
            "package p\n\nconst Max = 3\n\nfunc B() {}\n\nfunc a() {}\n",
        ),
        (
            SupportLang::Rust,
            "const MAX: i32 = 3;\n\npub fn b() {}\n\nfn a() {}\n",
        ),
        (
            SupportLang::Java,
            "class K {\n  public void b() {}\n  private void a() {}\n}\n",
        ),
        (
            SupportLang::Kotlin,
            "const val MAX = 3\n\nfun b() {}\n\nprivate fun a() {}\n",
        ),
        (
            SupportLang::TypeScript,
            "class K {\n  b() {}\n  private a() {}\n}\n",
        ),
        (
            SupportLang::Python,
            "class K:\n    def __init__(self):\n        pass\n\n    @property\n    def b(self):\n        pass\n\n    def _a(self):\n        pass\n",
        ),
        (
            SupportLang::Python,
            "def outer():\n    def _inner():\n        pass\n\n    def run():\n        pass\n\n    return run\n",
        ),
        (
            SupportLang::Java,
            "class K {\n  @SuppressWarnings(\"private\")\n  void a() {}\n  void b() {}\n}\n",
        ),
        (
            SupportLang::Java,
            "class K {\n  private K() {}\n  public void b() {}\n}\n",
        ),
        (
            SupportLang::Java,
            "class K {\n  private int x;\n  int y;\n  void a() {}\n}\n",
        ),
        (
            SupportLang::Cpp,
            "class K {\n  int x_;\npublic:\n  void a();\n};\n",
        ),
        (
            SupportLang::Go,
            "package p\n\nfunc main() {}\n\nfunc Run() {}\n",
        ),
        (SupportLang::Rust, "fn main() {}\n\npub fn run() {}\n"),
        (SupportLang::Python, "def f():\n    pass\n\n_ = f\n"),
        (
            SupportLang::C,
            "#define MAX 3\nstatic const int MIN = 1;\nconst char *p(int a);\nstatic void a(void) {}\n\nvoid b(void) {}\n\nconst char *q(int a);\n",
        ),
        (
            SupportLang::Cpp,
            "constexpr int MAX = 3;\nclass K {\n  K();\n  ~K();\n  int x_;\npublic:\n  explicit K(int a) : x_(a) {}\n  K &operator=(const K &o);\n  K &get() { return *this; }\nprivate:\n  void a();\n};\nstruct P {\n  void run();\nprivate:\n  void hid();\n};\n",
        ),
    ];

    for (lang, source) in cases {
        assert!(lines(lang, source).is_empty(), "{lang:?}: {source}");
    }
}

#[test]
fn only_the_first_public_member_after_a_private_one_is_reported() {
    let source = "def _a():\n    pass\n\ndef b():\n    pass\n\ndef c():\n    pass\n";

    assert_eq!(lines(SupportLang::Python, source), [4]);
}

#[test]
fn a_finding_on_a_decorated_function_is_on_its_decorator() {
    let source = "def _a():\n    pass\n\n@property\ndef b():\n    pass\n";

    assert_eq!(lines(SupportLang::Python, source), [4]);
}
