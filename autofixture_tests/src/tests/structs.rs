use rs_autofixture::AutoFixture;
use rs_autofixture::fixture::Fixture;
use rs_autofixture::fixture::auto_fixture::AutoFixture;

#[derive(AutoFixture)]
pub struct NamedFields {
    a: u32,
    b: i64,
    c: bool,
}

#[test]
fn named_struct_creates_successfully() {
    let mut f = Fixture::new();
    let _instance: NamedFields = f.create();
}

#[test]
fn named_struct_fields_vary() {
    let mut f = Fixture::new();

    let instances: Vec<NamedFields> = f.create_many(10).collect();

    let all_same_a = instances.windows(2).all(|w| w[0].a == w[1].a);

    assert!(
        !all_same_a,
        "expected field `a` to vary across 10 instances"
    );
}

#[derive(AutoFixture)]
pub struct TupleStruct(u8, u16, u32);

#[test]
fn tuple_struct_creates_successfully() {
    let mut f = Fixture::new();
    let _instance: TupleStruct = f.create();
}

#[test]
fn tuple_struct_fields_vary() {
    let mut f = Fixture::new();

    let instances: Vec<TupleStruct> = f.create_many(10).collect();

    let all_same = instances.windows(2).all(|w| w[0].2 == w[1].2);

    assert!(
        !all_same,
        "expected tuple field 2 to vary across 10 instances"
    );
}

#[derive(AutoFixture)]
pub struct UnitStruct;

#[test]
fn unit_struct_creates_successfully() {
    let mut f = Fixture::new();
    let _instance: UnitStruct = f.create();
}

#[derive(AutoFixture)]
pub struct Nested {
    inner: TupleStruct,
    flag: bool,
}

#[test]
fn nested_struct_creates_successfully() {
    let mut f = Fixture::new();
    let _instance: Nested = f.create();
}

#[test]
fn create_many_returns_correct_count() {
    let mut f = Fixture::new();

    let items: Vec<NamedFields> = f.create_many(5).collect();

    assert_eq!(items.len(), 5);
}

#[test]
fn builder_creates_successfully() {
    use rs_autofixture::fixture::builder::FixtureBuilder;

    let mut f = Fixture::new();
    let mut builder = NamedFields::build(&mut f);
    let _instance = builder.create();
}

#[test]
fn named_struct_builder_with_field_fixes_value() {
    use rs_autofixture::fixture::builder::FixtureBuilder;

    let mut f = Fixture::new();

    let instance = f.build::<NamedFields>().with_a(42).with_b(-7).create();

    assert_eq!(instance.a, 42);
    assert_eq!(instance.b, -7);
}

#[test]
fn named_struct_builder_leaves_unset_fields_random() {
    use rs_autofixture::fixture::builder::FixtureBuilder;

    let mut f = Fixture::new();

    let instances: Vec<NamedFields> = (0..10)
        .map(|_| f.build::<NamedFields>().with_a(1).create())
        .collect();

    let all_same_b = instances.windows(2).all(|w| w[0].b == w[1].b);

    assert!(
        !all_same_b,
        "expected unset field `b` to still vary across 10 instances"
    );
}

#[test]
fn tuple_struct_builder_with_field_fixes_value() {
    use rs_autofixture::fixture::builder::FixtureBuilder;

    let mut f = Fixture::new();

    let instance = f.build::<TupleStruct>().with_0(1).with_2(99).create();

    assert_eq!(instance.0, 1);
    assert_eq!(instance.2, 99);
}

#[derive(AutoFixture)]
pub struct EmptyableFields {
    label: String,
    nickname: Option<String>,
    tags: Vec<String>,
}

#[derive(AutoFixture)]
pub struct EmptyableTupleFields(Option<u32>, Vec<u8>);

#[test]
fn named_struct_builder_without_string_field_is_blank() {
    use rs_autofixture::fixture::builder::FixtureBuilder;

    let mut f = Fixture::new();

    let instance = f.build::<EmptyableFields>().without_label().create();

    assert_eq!(instance.label, "");
}

#[test]
fn named_struct_builder_without_option_field_is_none() {
    use rs_autofixture::fixture::builder::FixtureBuilder;

    let mut f = Fixture::new();

    let instance = f.build::<EmptyableFields>().without_nickname().create();

    assert_eq!(instance.nickname, None);
}

#[test]
fn named_struct_builder_without_vec_field_is_empty() {
    use rs_autofixture::fixture::builder::FixtureBuilder;

    let mut f = Fixture::new();

    let instance = f.build::<EmptyableFields>().without_tags().create();

    assert!(instance.tags.is_empty());
}

#[test]
fn named_struct_builder_combines_with_and_without() {
    use rs_autofixture::fixture::builder::FixtureBuilder;

    let mut f = Fixture::new();

    let instance = f
        .build::<EmptyableFields>()
        .with_label("fixed".to_string())
        .without_nickname()
        .without_tags()
        .create();

    assert_eq!(instance.label, "fixed");
    assert_eq!(instance.nickname, None);
    assert!(instance.tags.is_empty());
}

#[test]
fn tuple_struct_builder_without_field_uses_empty_value() {
    use rs_autofixture::fixture::builder::FixtureBuilder;

    let mut f = Fixture::new();

    let instance = f
        .build::<EmptyableTupleFields>()
        .without_0()
        .without_1()
        .create();

    assert_eq!(instance.0, None);
    assert!(instance.1.is_empty());
}

#[derive(AutoFixture)]
pub struct HasName {
    name: String,
    id: u32,
}

#[test]
fn freeze_propagates_into_derived_struct_fields() {
    // The derive macro's generated `create()` calls `String::create(f)` and
    // `u32::create(f)` directly for these fields.
    //
    // Since those types now check the frozen registry themselves,
    // freezing them here propagates into every struct that has a field of
    // that exact type.
    let mut f = Fixture::new();

    let frozen_name: String = f.freeze();
    let frozen_id: u32 = f.freeze();

    let a: HasName = f.create();
    let b: HasName = f.create();

    assert_eq!(a.name, frozen_name);
    assert_eq!(b.name, frozen_name);
    assert_eq!(a.id, frozen_id);
    assert_eq!(b.id, frozen_id);
}

#[derive(AutoFixture, Clone)]
#[fixture(can_freeze)]
pub struct Author {
    name: String,
    age: u32,
}

#[derive(AutoFixture)]
pub struct Book {
    title: String,
    author: Author,
}

#[test]
fn freeze_clone_struct_shares_every_field_but_not_unrelated_values() {
    let mut f = Fixture::new();

    let frozen_author: Author = f.freeze();
    let book1: Book = f.create();
    let book2: Book = f.create();

    assert_eq!(book1.author.name, frozen_author.name,);

    assert_eq!(book1.author.age, frozen_author.age,);

    assert_eq!(book2.author.name, frozen_author.name,);

    assert_eq!(book2.author.age, frozen_author.age,);

    // Freezing `Author` as a whole doesn't also freeze the `String` type
    // globally.
    //
    // Each book's own, unrelated `title` field still varies.
    assert_ne!(book1.title, book2.title);
}

#[test]
fn inject_registers_the_exact_given_instance() {
    // Unlike `freeze`, `inject` never calls `create()` - it just registers
    // the instance the caller already built.
    let mut f = Fixture::new();

    let author = Author {
        name: "Keanu Reeves".to_string(),
        age: 42,
    };

    f.inject(author.clone());

    let book1: Book = f.create();
    let book2: Book = f.create();

    assert_eq!(book1.author.name, "Keanu Reeves");
    assert_eq!(book1.author.age, 42);
    assert_eq!(book2.author.name, "Keanu Reeves");
    assert_eq!(book2.author.age, 42);
}

/// Fields named with raw identifiers (`r#type`, `r#match`, etc)
/// let structs use Rust keywords as field names.
#[derive(AutoFixture)]
pub struct RawIdentFields {
    r#type: String,
    r#match: Option<u32>,
    r#struct: Vec<u8>,
    normal: u32,
}

#[test]
fn raw_ident_struct_creates_successfully() {
    let mut f = Fixture::new();
    let instance: RawIdentFields = f.create();

    assert!(!instance.r#type.is_empty());
}

#[test]
fn raw_ident_struct_builder_with_strips_raw_prefix() {
    use rs_autofixture::fixture::builder::FixtureBuilder;

    let mut f = Fixture::new();

    let instance = f
        .build::<RawIdentFields>()
        .with_type("kind".to_string())
        .with_match(Some(7))
        .create();

    assert_eq!(instance.r#type, "kind");
    assert_eq!(instance.r#match, Some(7));
}

#[test]
fn raw_ident_struct_builder_without_strips_raw_prefix() {
    use rs_autofixture::fixture::builder::FixtureBuilder;

    let mut f = Fixture::new();

    let instance = f
        .build::<RawIdentFields>()
        .without_type()
        .without_match()
        .without_struct()
        .create();

    assert_eq!(instance.r#type, "");
    assert_eq!(instance.r#match, None);
    assert!(instance.r#struct.is_empty());
}

/// A raw identifier as the type name itself.
#[allow(non_camel_case_types)]
#[derive(AutoFixture)]
pub struct r#async {
    r#type: u32,
}

#[test]
fn raw_ident_struct_name_creates_successfully() {
    use rs_autofixture::fixture::builder::FixtureBuilder;

    let mut f = Fixture::new();

    let _instance: r#async = f.create();
    let built = f.build::<r#async>().with_type(3).create();

    assert_eq!(built.r#type, 3);
}
