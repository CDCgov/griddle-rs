use griddler::{Experiment, struct_product};

struct_product! {
    #[derive(Clone)]
    pub struct A {
        a: usize
    }

    #[derive(Clone)]
    struct B {
        b: usize
    }

    #[derive(Clone)]
    pub struct C {
        c: String
    }

    pub product P;
}

#[test]
fn product_converts_with_from() {
    let experiment = Experiment::new(vec![A { a: 1 }])
        * Experiment::new(vec![B { b: 2 }])
        * Experiment::new(vec![C {
            c: String::from("three"),
        }]);

    let products: Vec<P> = experiment.into_iter().map(Into::into).collect();

    assert_eq!(products.len(), 1);
    assert_eq!(products[0].a, 1);
    assert_eq!(products[0].b, 2);
    assert_eq!(products[0].c, "three");
}

#[test]
fn fields_are_public() {
    let value = A { a: 4 };
    assert_eq!(value.a, 4);
}
