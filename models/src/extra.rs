use sea_orm::{ActiveValue, IntoActiveValue};
use super::sea_orm_active_enums::FieldAge;
use super::sea_orm_active_enums::FieldEmail;
use super::sea_orm_active_enums::FieldFirstname;
use super::sea_orm_active_enums::FieldHeight;
use super::sea_orm_active_enums::FieldLastname;
use super::sea_orm_active_enums::FieldPhone;
use super::sea_orm_active_enums::FieldWeight;
use crate::sea_orm_active_enums::{RecurrenceFreq, Type};

impl IntoActiveValue<RecurrenceFreq> for RecurrenceFreq {
    fn into_active_value(self) -> ActiveValue<RecurrenceFreq> {
        ActiveValue::Set(self)
    }
}

impl IntoActiveValue<Type> for Type {
    fn into_active_value(self) -> ActiveValue<Type> {
        ActiveValue::Set(self)
    }
}

impl IntoActiveValue<FieldAge> for FieldAge {
    fn into_active_value(self) -> ActiveValue<FieldAge> {
        ActiveValue::Set(self)
    }
}

impl IntoActiveValue<FieldEmail> for FieldEmail {
    fn into_active_value(self) -> ActiveValue<FieldEmail> {
        ActiveValue::Set(self)
    }
}
impl IntoActiveValue<FieldPhone> for FieldPhone {
    fn into_active_value(self) -> ActiveValue<FieldPhone> {
        ActiveValue::Set(self)
    }
}
impl IntoActiveValue<FieldFirstname> for FieldFirstname {
    fn into_active_value(self) -> ActiveValue<FieldFirstname> {
        ActiveValue::Set(self)
    }
}
impl IntoActiveValue<FieldLastname> for FieldLastname {
    fn into_active_value(self) -> ActiveValue<FieldLastname> {
        ActiveValue::Set(self)
    }
}
impl IntoActiveValue<FieldHeight> for FieldHeight {
    fn into_active_value(self) -> ActiveValue<FieldHeight> {
        ActiveValue::Set(self)
    }
}
impl IntoActiveValue<FieldWeight> for FieldWeight {
    fn into_active_value(self) -> ActiveValue<FieldWeight> {
        ActiveValue::Set(self)
    }
}
