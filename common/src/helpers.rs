pub mod seaorm {
    #[macro_export]
    macro_rules! copy_if_not_present {
        ($model:expr, $model2:expr, $( $field:ident ),* ) => {
            $(
                if $model.$field.is_not_set() {
                    $model.$field = Set($model2.$field);
                }
            )*
        };
    }
}