use super::EncodeError;
use super::basic::VariableByteInteger;
use super::basic::fixed_header;
use super::basic::user_properties_iter;
use crate::Auth;
use crate::AuthHeaderFlags;
use crate::AuthProperties;
use crate::AuthReasonCode;
use crate::AuthenticationKind;
use crate::ControlPacketType;
use crate::Property;
use encode::ByteEncoder;
use encode::Encodable;

impl<E> Encodable<E> for AuthProperties
where
    E: ByteEncoder,
    EncodeError: From<E::Error>,
{
    type Error = EncodeError;

    fn encode(&self, encoder: &mut E) -> Result<(), Self::Error> {
        let reason_string = self.reason_string.clone().map(Property::ReasonString);
        let auth = match &self.authentication {
            Some(AuthenticationKind::WithoutData { method }) => {
                (Some(Property::AuthenticationMethod(method.clone())), None)
            }
            Some(AuthenticationKind::WithData { method, data }) => (
                Some(Property::AuthenticationMethod(method.clone())),
                Some(Property::AuthenticationData(data.clone())),
            ),
            None => (None, None),
        };
        let user_properties = user_properties_iter(&self.user_properties);

        encode::combinators::LengthPrefix::<_, VariableByteInteger, _>::new((
            reason_string,
            auth,
            user_properties,
        ))
        .encode(encoder)
    }
}

impl<E> Encodable<E> for Auth
where
    E: ByteEncoder,
    EncodeError: From<E::Error>,
{
    type Error = EncodeError;

    fn encode(&self, encoder: &mut E) -> Result<(), Self::Error> {
        fixed_header(ControlPacketType::Auth, u8::from(AuthHeaderFlags)).encode(encoder)?;

        encode::combinators::LengthPrefix::<_, VariableByteInteger, Self::Error>::new(
            encode::combinators::Cond::new(
                (
                    encode::combinators::FromError::new(self.reason_code),
                    &self.properties,
                ),
                |(reason_code, properties)| {
                    let success = *reason_code.as_ref() == AuthReasonCode::Success;
                    let no_properties = properties.is_empty();

                    !(success && no_properties)
                },
            ),
        )
        .encode(encoder)
    }
}
