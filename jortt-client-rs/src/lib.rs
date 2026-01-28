#[allow(unused_imports)]
use progenitor_client::{encode_path, ClientHooks, OperationInfo, RequestBuilderExt};
#[allow(unused_imports)]
pub use progenitor_client::{ByteStream, ClientInfo, Error, ResponseValue};
/// Types used as operation parameters and responses.
#[allow(clippy::all)]
pub mod types {
    /// Error types.
    pub mod error {
        /// Error from a `TryFrom` or `FromStr` implementation.
        pub struct ConversionError(::std::borrow::Cow<'static, str>);
        impl ::std::error::Error for ConversionError {}
        impl ::std::fmt::Display for ConversionError {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
                ::std::fmt::Display::fmt(&self.0, f)
            }
        }

        impl ::std::fmt::Debug for ConversionError {
            fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> Result<(), ::std::fmt::Error> {
                ::std::fmt::Debug::fmt(&self.0, f)
            }
        }

        impl From<&'static str> for ConversionError {
            fn from(value: &'static str) -> Self {
                Self(value.into())
            }
        }

        impl From<String> for ConversionError {
            fn from(value: String) -> Self {
                Self(value.into())
            }
        }
    }

    ///Creates (and optionally sends) a credit Invoice
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Creates (and optionally sends) a credit Invoice",
    ///  "type": "object",
    ///  "properties": {
    ///    "send_method": {
    ///      "description": "How the Invoice should be sent",
    ///      "examples": [
    ///        "email"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "email",
    ///        "peppol",
    ///        "self"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CreateCreditInvoice {
        ///How the Invoice should be sent
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub send_method: ::std::option::Option<CreateCreditInvoiceSendMethod>,
    }

    impl ::std::convert::From<&CreateCreditInvoice> for CreateCreditInvoice {
        fn from(value: &CreateCreditInvoice) -> Self {
            value.clone()
        }
    }

    impl ::std::default::Default for CreateCreditInvoice {
        fn default() -> Self {
            Self {
                send_method: Default::default(),
            }
        }
    }

    ///How the Invoice should be sent
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "How the Invoice should be sent",
    ///  "examples": [
    ///    "email"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "email",
    ///    "peppol",
    ///    "self"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum CreateCreditInvoiceSendMethod {
        #[serde(rename = "email")]
        Email,
        #[serde(rename = "peppol")]
        Peppol,
        #[serde(rename = "self")]
        Self_,
    }

    impl ::std::convert::From<&Self> for CreateCreditInvoiceSendMethod {
        fn from(value: &CreateCreditInvoiceSendMethod) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for CreateCreditInvoiceSendMethod {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Email => f.write_str("email"),
                Self::Peppol => f.write_str("peppol"),
                Self::Self_ => f.write_str("self"),
            }
        }
    }

    impl ::std::str::FromStr for CreateCreditInvoiceSendMethod {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "email" => Ok(Self::Email),
                "peppol" => Ok(Self::Peppol),
                "self" => Ok(Self::Self_),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for CreateCreditInvoiceSendMethod {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for CreateCreditInvoiceSendMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for CreateCreditInvoiceSendMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///Creates a Customer
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Creates a Customer",
    ///  "type": "object",
    ///  "required": [
    ///    "customer_name",
    ///    "is_private"
    ///  ],
    ///  "properties": {
    ///    "additional_information": {
    ///      "description": "Extra Customer information",
    ///      "examples": [
    ///        "this is extra info"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_city": {
    ///      "description": "City of the address of a Customer (required when
    /// `is_private` is `false`)",
    ///      "examples": [
    ///        "Amsterdam"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_country_code": {
    ///      "description": "Country code of a Customer in [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2)\nformat (required when `is_private` is `false`, defaults to `NL`)\n",
    ///      "examples": [
    ///        "NL"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_extra_information": {
    ///      "description": "Extra line of Customer address information",
    ///      "examples": [
    ///        "2nd floor"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_postal_code": {
    ///      "description": "Postal code of the address of a Customer (required
    /// when `is_private` is `false`)",
    ///      "examples": [
    ///        "1012 AB"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_street": {
    ///      "description": "Street and house number of the address of a
    /// Customer (required when `is_private` is `false`)",
    ///      "examples": [
    ///        "Rozengracht 75a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "attn": {
    ///      "description": "To the attention of",
    ///      "examples": [
    ///        "Finance Department"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "cc_emails": {
    ///      "description": "An array of e-mail addresses to CC when the Invoice
    /// is sent",
    ///      "examples": [
    ///        [
    ///          "example@email.com",
    ///          "example2@email.com"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "citizen_service_number": {
    ///      "description": "Citizen service number (BSN-nummer) of a Customer
    /// (applicable when `is_private` is `true`)",
    ///      "examples": [
    ///        "123456789"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "coc_number": {
    ///      "description": "The Chamber of Commerce number (KvK-nummer) of a
    /// Customer (applicable when `is_private` is `false`)",
    ///      "examples": [
    ///        "41202536"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_name": {
    ///      "description": "Either a company name (when `is_private` is `false`) or a private person's full name (when `is_private` is `true`)",
    ///      "examples": [
    ///        "Jortt"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "date_of_birth": {
    ///      "description": "Date of birth of a Customer (applicable when
    /// `is_private` is `true`)",
    ///      "examples": [
    ///        "1985-04-29"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "default_discount_description": {
    ///      "description": "Description a default discount to apply to any
    /// invoices or estimates created for this customer",
    ///      "examples": [
    ///        "this is a description example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "default_discount_percentage": {
    ///      "description": "The default discount to apply expressed as a
    /// percentage",
    ///      "examples": [
    ///        21
    ///      ],
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "default_label_id": {
    ///      "description": "Resource identifier (UUID) of the label to be set
    /// as default for a customer, which will automatically be\napplied to their
    /// invoices & estimates.\n",
    ///      "examples": [
    ///        "57aab2d0-16b8-013d-3d2c-42742b204134"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "default_ledger_account_id": {
    ///      "description": "Resource identifier (UUID) of the ledger account to
    /// be set as default for a customer, which will\nautomatically be applied
    /// to their invoices.\n",
    ///      "examples": [
    ///        "61a5b600-16bc-013d-3d2d-42742b204134"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "email": {
    ///      "description": "E-mail address to send the Invoice to",
    ///      "examples": [
    ///        "example@email.com"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "email_salutation": {
    ///      "description": "Salutation used in the e-mail (template) when
    /// sending an Invoice",
    ///      "examples": [
    ///        "Geachte mevrouw,"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "first_name": {
    ///      "description": "First name of a Customer (applicable when
    /// `is_private` is `true`)",
    ///      "examples": [
    ///        "Jane"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "initials": {
    ///      "description": "Initials of a Customer (applicable when
    /// `is_private` is `true`)",
    ///      "examples": [
    ///        "FL"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "invoice_language": {
    ///      "description": "The language in which the Invoice will be
    /// translated",
    ///      "examples": [
    ///        "nl"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "nl",
    ///        "de",
    ///        "en",
    ///        "fr",
    ///        "es"
    ///      ]
    ///    },
    ///    "is_private": {
    ///      "description": "Whether this Customer is a private person (`true`)
    /// or a company (`false`)",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "last_name": {
    ///      "description": "Last name of a Customer (applicable when
    /// `is_private` is `true`)",
    ///      "examples": [
    ///        "Doe"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "payment_method_invoice": {
    ///      "description": "How the Invoice can be paid. Determines the payment instructions printed on the Invoice. Choose from:\n  - `already_paid` when the Invoice has already been paid. No payment instructions will be printed on the Invoice.\n  - `pay_later` will print payment instructions on the Invoice.\n  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com). Only for Jortt Plus users.\n\nThe default is `pay_later`.\n",
    ///      "examples": [
    ///        "pay_later"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "pay_later",
    ///        "direct_debit",
    ///        "already_paid"
    ///      ]
    ///    },
    ///    "payment_term": {
    ///      "description": "Payment term for Invoices (in days, defaults to
    /// 30)",
    ///      "examples": [
    ///        30
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "peppol_identifier": {
    ///      "description": "Code used to identify a Peppol legal entity. Used
    /// when sending invoices via Peppol",
    ///      "examples": [
    ///        12345677
    ///      ],
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "peppol_scheme_code": {
    ///      "description": "Prefix describing the scheme of the peppol
    /// identifier. Used when sending invoices via Peppol",
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "phonenumber": {
    ///      "description": "A Customer's phone number",
    ///      "examples": [
    ///        "+31658798654"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "reference": {
    ///      "description": "Custom reference (for example the ID of a customer
    /// in an external CRM)",
    ///      "examples": [
    ///        "BX123-123"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "salutation": {
    ///      "description": "The way a Customer is addressed (applicable when
    /// `is_private` is `true`)",
    ///      "examples": [
    ///        "madam"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "sir",
    ///        "madam",
    ///        "family"
    ///      ]
    ///    },
    ///    "shift_vat": {
    ///      "description": "Whether or not to shift the VAT for a Customer
    /// (applicable when `is_private` is `false`)",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "vat_number": {
    ///      "description": "The VAT number (BTW-nummer) of a Customer (applicable when `is_private` is `false` and `shift_vat` is\n`true`)\n",
    ///      "examples": [
    ///        "NL000099998B57"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "website": {
    ///      "description": "A Customer's website",
    ///      "examples": [
    ///        "www.example.com"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CreateCustomer {
        ///Extra Customer information
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub additional_information: ::std::option::Option<::std::string::String>,
        ///City of the address of a Customer (required when `is_private` is
        /// `false`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub address_city: ::std::option::Option<::std::string::String>,
        ///Country code of a Customer in [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2)
        ///format (required when `is_private` is `false`, defaults to `NL`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub address_country_code: ::std::option::Option<::std::string::String>,
        ///Extra line of Customer address information
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub address_extra_information: ::std::option::Option<::std::string::String>,
        ///Postal code of the address of a Customer (required when `is_private`
        /// is `false`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub address_postal_code: ::std::option::Option<::std::string::String>,
        ///Street and house number of the address of a Customer (required when
        /// `is_private` is `false`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub address_street: ::std::option::Option<::std::string::String>,
        ///To the attention of
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub attn: ::std::option::Option<::std::string::String>,
        ///An array of e-mail addresses to CC when the Invoice is sent
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub cc_emails: ::std::vec::Vec<::std::string::String>,
        ///Citizen service number (BSN-nummer) of a Customer (applicable when
        /// `is_private` is `true`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub citizen_service_number: ::std::option::Option<::std::string::String>,
        ///The Chamber of Commerce number (KvK-nummer) of a Customer
        /// (applicable when `is_private` is `false`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub coc_number: ::std::option::Option<::std::string::String>,
        ///Either a company name (when `is_private` is `false`) or a private
        /// person's full name (when `is_private` is `true`)
        pub customer_name: ::std::string::String,
        ///Date of birth of a Customer (applicable when `is_private` is `true`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub date_of_birth: ::std::option::Option<::chrono::naive::NaiveDate>,
        ///Description a default discount to apply to any invoices or estimates
        /// created for this customer
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub default_discount_description: ::std::option::Option<::std::string::String>,
        ///The default discount to apply expressed as a percentage
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub default_discount_percentage: ::std::option::Option<i64>,
        ///Resource identifier (UUID) of the label to be set as default for a
        /// customer, which will automatically be applied to their
        /// invoices & estimates.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub default_label_id: ::std::option::Option<::std::string::String>,
        ///Resource identifier (UUID) of the ledger account to be set as
        /// default for a customer, which will automatically be applied
        /// to their invoices.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub default_ledger_account_id: ::std::option::Option<::std::string::String>,
        ///E-mail address to send the Invoice to
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub email: ::std::option::Option<::std::string::String>,
        ///Salutation used in the e-mail (template) when sending an Invoice
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub email_salutation: ::std::option::Option<::std::string::String>,
        ///First name of a Customer (applicable when `is_private` is `true`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub first_name: ::std::option::Option<::std::string::String>,
        ///Initials of a Customer (applicable when `is_private` is `true`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub initials: ::std::option::Option<::std::string::String>,
        ///The language in which the Invoice will be translated
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub invoice_language: ::std::option::Option<CreateCustomerInvoiceLanguage>,
        ///Whether this Customer is a private person (`true`) or a company
        /// (`false`)
        pub is_private: bool,
        ///Last name of a Customer (applicable when `is_private` is `true`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub last_name: ::std::option::Option<::std::string::String>,
        ///How the Invoice can be paid. Determines the payment instructions
        /// printed on the Invoice. Choose from:
        ///  - `already_paid` when the Invoice has already been paid. No payment
        ///    instructions will be printed on the Invoice.
        ///  - `pay_later` will print payment instructions on the Invoice.
        ///  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com).
        ///    Only for Jortt Plus users.
        ///
        ///The default is `pay_later`.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub payment_method_invoice: ::std::option::Option<CreateCustomerPaymentMethodInvoice>,
        ///Payment term for Invoices (in days, defaults to 30)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub payment_term: ::std::option::Option<i32>,
        ///Code used to identify a Peppol legal entity. Used when sending
        /// invoices via Peppol
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub peppol_identifier: ::std::option::Option<i64>,
        ///Prefix describing the scheme of the peppol identifier. Used when
        /// sending invoices via Peppol
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub peppol_scheme_code: ::std::option::Option<i64>,
        ///A Customer's phone number
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub phonenumber: ::std::option::Option<::std::string::String>,
        ///Custom reference (for example the ID of a customer in an external
        /// CRM)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reference: ::std::option::Option<::std::string::String>,
        ///The way a Customer is addressed (applicable when `is_private` is
        /// `true`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub salutation: ::std::option::Option<CreateCustomerSalutation>,
        ///Whether or not to shift the VAT for a Customer (applicable when
        /// `is_private` is `false`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub shift_vat: ::std::option::Option<bool>,
        ///The VAT number (BTW-nummer) of a Customer (applicable when
        /// `is_private` is `false` and `shift_vat` is `true`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub vat_number: ::std::option::Option<::std::string::String>,
        ///A Customer's website
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub website: ::std::option::Option<::std::string::String>,
    }

    impl ::std::convert::From<&CreateCustomer> for CreateCustomer {
        fn from(value: &CreateCustomer) -> Self {
            value.clone()
        }
    }

    ///The language in which the Invoice will be translated
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The language in which the Invoice will be translated",
    ///  "examples": [
    ///    "nl"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "nl",
    ///    "de",
    ///    "en",
    ///    "fr",
    ///    "es"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum CreateCustomerInvoiceLanguage {
        #[serde(rename = "nl")]
        Nl,
        #[serde(rename = "de")]
        De,
        #[serde(rename = "en")]
        En,
        #[serde(rename = "fr")]
        Fr,
        #[serde(rename = "es")]
        Es,
    }

    impl ::std::convert::From<&Self> for CreateCustomerInvoiceLanguage {
        fn from(value: &CreateCustomerInvoiceLanguage) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for CreateCustomerInvoiceLanguage {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Nl => f.write_str("nl"),
                Self::De => f.write_str("de"),
                Self::En => f.write_str("en"),
                Self::Fr => f.write_str("fr"),
                Self::Es => f.write_str("es"),
            }
        }
    }

    impl ::std::str::FromStr for CreateCustomerInvoiceLanguage {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "nl" => Ok(Self::Nl),
                "de" => Ok(Self::De),
                "en" => Ok(Self::En),
                "fr" => Ok(Self::Fr),
                "es" => Ok(Self::Es),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for CreateCustomerInvoiceLanguage {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for CreateCustomerInvoiceLanguage {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for CreateCustomerInvoiceLanguage {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///How the Invoice can be paid. Determines the payment instructions printed
    /// on the Invoice. Choose from:
    ///  - `already_paid` when the Invoice has already been paid. No payment
    ///    instructions will be printed on the Invoice.
    ///  - `pay_later` will print payment instructions on the Invoice.
    ///  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com).
    ///    Only for Jortt Plus users.
    ///
    ///The default is `pay_later`.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "How the Invoice can be paid. Determines the payment instructions printed on the Invoice. Choose from:\n  - `already_paid` when the Invoice has already been paid. No payment instructions will be printed on the Invoice.\n  - `pay_later` will print payment instructions on the Invoice.\n  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com). Only for Jortt Plus users.\n\nThe default is `pay_later`.\n",
    ///  "examples": [
    ///    "pay_later"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "pay_later",
    ///    "direct_debit",
    ///    "already_paid"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum CreateCustomerPaymentMethodInvoice {
        #[serde(rename = "pay_later")]
        PayLater,
        #[serde(rename = "direct_debit")]
        DirectDebit,
        #[serde(rename = "already_paid")]
        AlreadyPaid,
    }

    impl ::std::convert::From<&Self> for CreateCustomerPaymentMethodInvoice {
        fn from(value: &CreateCustomerPaymentMethodInvoice) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for CreateCustomerPaymentMethodInvoice {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::PayLater => f.write_str("pay_later"),
                Self::DirectDebit => f.write_str("direct_debit"),
                Self::AlreadyPaid => f.write_str("already_paid"),
            }
        }
    }

    impl ::std::str::FromStr for CreateCustomerPaymentMethodInvoice {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "pay_later" => Ok(Self::PayLater),
                "direct_debit" => Ok(Self::DirectDebit),
                "already_paid" => Ok(Self::AlreadyPaid),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for CreateCustomerPaymentMethodInvoice {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for CreateCustomerPaymentMethodInvoice {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for CreateCustomerPaymentMethodInvoice {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///The way a Customer is addressed (applicable when `is_private` is `true`)
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The way a Customer is addressed (applicable when
    /// `is_private` is `true`)",
    ///  "examples": [
    ///    "madam"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "sir",
    ///    "madam",
    ///    "family"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum CreateCustomerSalutation {
        #[serde(rename = "sir")]
        Sir,
        #[serde(rename = "madam")]
        Madam,
        #[serde(rename = "family")]
        Family,
    }

    impl ::std::convert::From<&Self> for CreateCustomerSalutation {
        fn from(value: &CreateCustomerSalutation) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for CreateCustomerSalutation {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Sir => f.write_str("sir"),
                Self::Madam => f.write_str("madam"),
                Self::Family => f.write_str("family"),
            }
        }
    }

    impl ::std::str::FromStr for CreateCustomerSalutation {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "sir" => Ok(Self::Sir),
                "madam" => Ok(Self::Madam),
                "family" => Ok(Self::Family),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for CreateCustomerSalutation {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for CreateCustomerSalutation {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for CreateCustomerSalutation {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///Creates (and optionally sends) an Invoice
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Creates (and optionally sends) an Invoice",
    ///  "type": "object",
    ///  "properties": {
    ///    "customer_id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "delivery_period": {
    ///      "description": "Determines the profit and loss period start date of
    /// this Invoice. If `delivery_period_end` is not present the period is one
    /// month. **Required** if `delivery_period_end` is present.\n",
    ///      "examples": [
    ///        "2020-02-01"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "delivery_period_end": {
    ///      "description": "Determines the profit and loss period end date of
    /// this Invoice",
    ///      "examples": [
    ///        "2020-02-01"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "discounts": {
    ///      "description": "Discounts applied to the invoice",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "percentage"
    ///        ],
    ///        "properties": {
    ///          "description": {
    ///            "description": "Description of the discount",
    ///            "examples": [
    ///              "this is a description example"
    ///            ],
    ///            "type": "string"
    ///          },
    ///          "percentage": {
    ///            "description": "The discount to apply expressed as a
    /// percentage",
    ///            "examples": [
    ///              21
    ///            ],
    ///            "type": "integer",
    ///            "format": "int64"
    ///          }
    ///        }
    ///      }
    ///    },
    ///    "introduction": {
    ///      "description": "Comments printed on the Invoice (above the line
    /// items)",
    ///      "examples": [
    ///        "example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "invoice_date": {
    ///      "description": "Date of the Invoice (determines the VAT period)",
    ///      "examples": [
    ///        "2020-02-23"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "label_ids": {
    ///      "description": "An array of label ids for
    /// example['e508ba44-f8a9-4aa9-b4e8-8d071a3454c4',
    /// 'c2ea9b6d-dc5f-4af0-b1ec-46daa4d7a37b']",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "line_items": {
    ///      "description": "The line items of an Invoice",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "description"
    ///        ],
    ///        "properties": {
    ///          "amount_per_unit": {
    ///            "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///          },
    ///          "description": {
    ///            "description": "Description of the line item",
    ///            "examples": [
    ///              "this is a description example"
    ///            ],
    ///            "type": "string"
    ///          },
    ///          "ledger_account_id": {
    ///            "description": "Resource identifier (UUID) of the Ledger
    /// Account for this line_item",
    ///            "examples": [
    ///              "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///            ],
    ///            "type": "string"
    ///          },
    ///          "number_of_units": {
    ///            "description": "**Required**: Number of units of the line
    /// item as a string",
    ///            "examples": [
    ///              "3.14"
    ///            ],
    ///            "type": "string"
    ///          },
    ///          "units": {
    ///            "description": "(**deprecated** in favour of
    /// `number_of_units`) Number of units of the line item",
    ///            "examples": [
    ///              3.14
    ///            ],
    ///            "type": "number",
    ///            "format": "double"
    ///          },
    ///          "vat": {
    ///            "description": "(**deprecated** in favour of
    /// `vat_percentage`) VAT percentage of the line item",
    ///            "examples": [
    ///              21
    ///            ],
    ///            "type": "integer",
    ///            "format": "int64"
    ///          },
    ///          "vat_percentage": {
    ///            "description": "**Required**: VAT percentage of the line item
    /// as a string",
    ///            "examples": [
    ///              "21.0"
    ///            ],
    ///            "type": "string"
    ///          }
    ///        }
    ///      }
    ///    },
    ///    "net_amounts": {
    ///      "description": "Whether or not VAT is included in the
    /// `amount_per_unit` in the line item (this is typically used
    /// when\ninvoicing a private person rather than a company)\n",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "payment_method": {
    ///      "description": "How the Invoice can be paid. Determines the payment instructions printed on the Invoice. Choose from:\n  - `already_paid` when the Invoice has already been paid. No payment instructions will be printed on the Invoice.\n  - `pay_later` will print payment instructions on the Invoice.\n  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com). Only for Jortt Plus users.\n\nThe default is `pay_later`.\n",
    ///      "examples": [
    ///        "pay_later"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "pay_later",
    ///        "direct_debit",
    ///        "already_paid"
    ///      ]
    ///    },
    ///    "payment_term": {
    ///      "description": "Optional payment term for the Invoice. Defaults to
    /// the following first present value:\n  - The `payment_term` configured on
    /// the Customer (referenced by the `customer_id` param).\n  - The
    /// `payment_term` configured on the Organization (referenced by the
    /// `access_token`).\n  - The global default payment term (30 days).\n",
    ///      "examples": [
    ///        14
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "reference": {
    ///      "description": "Custom reference (for example an order ID)",
    ///      "examples": [
    ///        "123"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "remarks": {
    ///      "description": "Remarks printed on the Invoice (under the line
    /// items)",
    ///      "examples": [
    ///        "example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "send_method": {
    ///      "description": "How the Invoice should be sent",
    ///      "examples": [
    ///        "email"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "email",
    ///        "peppol",
    ///        "self"
    ///      ]
    ///    },
    ///    "sold_via_platform": {
    ///      "description": "Whether or not an Invoice is marked as having goods
    /// that are sold via a platform such as Amazon",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "tradename_id": {
    ///      "description": "The ID of the Tradename used for this Invoice. It
    /// should a resource identifier (UUID). If not set the default Organization
    /// will be used.\n",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CreateInvoice {
        ///Resource identifier (UUID)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub customer_id: ::std::option::Option<::std::string::String>,
        ///Determines the profit and loss period start date of this Invoice. If
        /// `delivery_period_end` is not present the period is one month.
        /// **Required** if `delivery_period_end` is present.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub delivery_period: ::std::option::Option<::chrono::naive::NaiveDate>,
        ///Determines the profit and loss period end date of this Invoice
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub delivery_period_end: ::std::option::Option<::chrono::naive::NaiveDate>,
        ///Discounts applied to the invoice
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub discounts: ::std::vec::Vec<CreateInvoiceDiscountsItem>,
        ///Comments printed on the Invoice (above the line items)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub introduction: ::std::option::Option<::std::string::String>,
        ///Date of the Invoice (determines the VAT period)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub invoice_date: ::std::option::Option<::chrono::naive::NaiveDate>,
        ///An array of label ids for
        /// example['e508ba44-f8a9-4aa9-b4e8-8d071a3454c4',
        /// 'c2ea9b6d-dc5f-4af0-b1ec-46daa4d7a37b']
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub label_ids: ::std::vec::Vec<::std::string::String>,
        ///The line items of an Invoice
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub line_items: ::std::vec::Vec<CreateInvoiceLineItemsItem>,
        ///Whether or not VAT is included in the `amount_per_unit` in the line
        /// item (this is typically used when invoicing a private person
        /// rather than a company)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub net_amounts: ::std::option::Option<bool>,
        ///How the Invoice can be paid. Determines the payment instructions
        /// printed on the Invoice. Choose from:
        ///  - `already_paid` when the Invoice has already been paid. No payment
        ///    instructions will be printed on the Invoice.
        ///  - `pay_later` will print payment instructions on the Invoice.
        ///  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com).
        ///    Only for Jortt Plus users.
        ///
        ///The default is `pay_later`.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub payment_method: ::std::option::Option<CreateInvoicePaymentMethod>,
        ///Optional payment term for the Invoice. Defaults to the following
        /// first present value:
        ///  - The `payment_term` configured on the Customer (referenced by the
        ///    `customer_id` param).
        ///  - The `payment_term` configured on the Organization (referenced by
        ///    the `access_token`).
        ///  - The global default payment term (30 days).
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub payment_term: ::std::option::Option<i32>,
        ///Custom reference (for example an order ID)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reference: ::std::option::Option<::std::string::String>,
        ///Remarks printed on the Invoice (under the line items)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub remarks: ::std::option::Option<::std::string::String>,
        ///How the Invoice should be sent
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub send_method: ::std::option::Option<CreateInvoiceSendMethod>,
        ///Whether or not an Invoice is marked as having goods that are sold
        /// via a platform such as Amazon
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub sold_via_platform: ::std::option::Option<bool>,
        ///The ID of the Tradename used for this Invoice. It should a resource
        /// identifier (UUID). If not set the default Organization will be used.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tradename_id: ::std::option::Option<::std::string::String>,
    }

    impl ::std::convert::From<&CreateInvoice> for CreateInvoice {
        fn from(value: &CreateInvoice) -> Self {
            value.clone()
        }
    }

    impl ::std::default::Default for CreateInvoice {
        fn default() -> Self {
            Self {
                customer_id: Default::default(),
                delivery_period: Default::default(),
                delivery_period_end: Default::default(),
                discounts: Default::default(),
                introduction: Default::default(),
                invoice_date: Default::default(),
                label_ids: Default::default(),
                line_items: Default::default(),
                net_amounts: Default::default(),
                payment_method: Default::default(),
                payment_term: Default::default(),
                reference: Default::default(),
                remarks: Default::default(),
                send_method: Default::default(),
                sold_via_platform: Default::default(),
                tradename_id: Default::default(),
            }
        }
    }

    ///`CreateInvoiceDiscountsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "percentage"
    ///  ],
    ///  "properties": {
    ///    "description": {
    ///      "description": "Description of the discount",
    ///      "examples": [
    ///        "this is a description example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "percentage": {
    ///      "description": "The discount to apply expressed as a percentage",
    ///      "examples": [
    ///        21
    ///      ],
    ///      "type": "integer",
    ///      "format": "int64"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CreateInvoiceDiscountsItem {
        ///Description of the discount
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///The discount to apply expressed as a percentage
        pub percentage: i64,
    }

    impl ::std::convert::From<&CreateInvoiceDiscountsItem> for CreateInvoiceDiscountsItem {
        fn from(value: &CreateInvoiceDiscountsItem) -> Self {
            value.clone()
        }
    }

    ///`CreateInvoiceLineItemsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "description"
    ///  ],
    ///  "properties": {
    ///    "amount_per_unit": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "description": {
    ///      "description": "Description of the line item",
    ///      "examples": [
    ///        "this is a description example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "ledger_account_id": {
    ///      "description": "Resource identifier (UUID) of the Ledger Account
    /// for this line_item",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "number_of_units": {
    ///      "description": "**Required**: Number of units of the line item as a
    /// string",
    ///      "examples": [
    ///        "3.14"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "units": {
    ///      "description": "(**deprecated** in favour of `number_of_units`)
    /// Number of units of the line item",
    ///      "examples": [
    ///        3.14
    ///      ],
    ///      "type": "number",
    ///      "format": "double"
    ///    },
    ///    "vat": {
    ///      "description": "(**deprecated** in favour of `vat_percentage`) VAT
    /// percentage of the line item",
    ///      "examples": [
    ///        21
    ///      ],
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "vat_percentage": {
    ///      "description": "**Required**: VAT percentage of the line item as a
    /// string",
    ///      "examples": [
    ///        "21.0"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CreateInvoiceLineItemsItem {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub amount_per_unit: ::std::option::Option<JorttV1EntitiesAmount>,
        ///Description of the line item
        pub description: ::std::string::String,
        ///Resource identifier (UUID) of the Ledger Account for this line_item
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ledger_account_id: ::std::option::Option<::std::string::String>,
        ///**Required**: Number of units of the line item as a string
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub number_of_units: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub units: ::std::option::Option<f64>,
        ///(**deprecated** in favour of `vat_percentage`) VAT percentage of the
        /// line item
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub vat: ::std::option::Option<i64>,
        ///**Required**: VAT percentage of the line item as a string
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub vat_percentage: ::std::option::Option<::std::string::String>,
    }

    impl ::std::convert::From<&CreateInvoiceLineItemsItem> for CreateInvoiceLineItemsItem {
        fn from(value: &CreateInvoiceLineItemsItem) -> Self {
            value.clone()
        }
    }

    ///How the Invoice can be paid. Determines the payment instructions printed
    /// on the Invoice. Choose from:
    ///  - `already_paid` when the Invoice has already been paid. No payment
    ///    instructions will be printed on the Invoice.
    ///  - `pay_later` will print payment instructions on the Invoice.
    ///  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com).
    ///    Only for Jortt Plus users.
    ///
    ///The default is `pay_later`.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "How the Invoice can be paid. Determines the payment instructions printed on the Invoice. Choose from:\n  - `already_paid` when the Invoice has already been paid. No payment instructions will be printed on the Invoice.\n  - `pay_later` will print payment instructions on the Invoice.\n  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com). Only for Jortt Plus users.\n\nThe default is `pay_later`.\n",
    ///  "examples": [
    ///    "pay_later"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "pay_later",
    ///    "direct_debit",
    ///    "already_paid"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum CreateInvoicePaymentMethod {
        #[serde(rename = "pay_later")]
        PayLater,
        #[serde(rename = "direct_debit")]
        DirectDebit,
        #[serde(rename = "already_paid")]
        AlreadyPaid,
    }

    impl ::std::convert::From<&Self> for CreateInvoicePaymentMethod {
        fn from(value: &CreateInvoicePaymentMethod) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for CreateInvoicePaymentMethod {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::PayLater => f.write_str("pay_later"),
                Self::DirectDebit => f.write_str("direct_debit"),
                Self::AlreadyPaid => f.write_str("already_paid"),
            }
        }
    }

    impl ::std::str::FromStr for CreateInvoicePaymentMethod {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "pay_later" => Ok(Self::PayLater),
                "direct_debit" => Ok(Self::DirectDebit),
                "already_paid" => Ok(Self::AlreadyPaid),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for CreateInvoicePaymentMethod {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for CreateInvoicePaymentMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for CreateInvoicePaymentMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///How the Invoice should be sent
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "How the Invoice should be sent",
    ///  "examples": [
    ///    "email"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "email",
    ///    "peppol",
    ///    "self"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum CreateInvoiceSendMethod {
        #[serde(rename = "email")]
        Email,
        #[serde(rename = "peppol")]
        Peppol,
        #[serde(rename = "self")]
        Self_,
    }

    impl ::std::convert::From<&Self> for CreateInvoiceSendMethod {
        fn from(value: &CreateInvoiceSendMethod) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for CreateInvoiceSendMethod {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Email => f.write_str("email"),
                Self::Peppol => f.write_str("peppol"),
                Self::Self_ => f.write_str("self"),
            }
        }
    }

    impl ::std::str::FromStr for CreateInvoiceSendMethod {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "email" => Ok(Self::Email),
                "peppol" => Ok(Self::Peppol),
                "self" => Ok(Self::Self_),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for CreateInvoiceSendMethod {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for CreateInvoiceSendMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for CreateInvoiceSendMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///Creates (and optionally sends) an Invoice V2
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Creates (and optionally sends) an Invoice V2",
    ///  "type": "object",
    ///  "properties": {
    ///    "customer_id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "delivery_period": {
    ///      "description": "Determines the profit and loss period start date of
    /// this Invoice. If `delivery_period_end` is not present the period is one
    /// month. **Required** if `delivery_period_end` is present.\n",
    ///      "examples": [
    ///        "2020-02-01"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "delivery_period_end": {
    ///      "description": "Determines the profit and loss period end date of
    /// this Invoice",
    ///      "examples": [
    ///        "2020-02-01"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "discounts": {
    ///      "description": "Discounts applied to the invoice",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "percentage"
    ///        ],
    ///        "properties": {
    ///          "description": {
    ///            "description": "Description of the discount",
    ///            "examples": [
    ///              "this is a description example"
    ///            ],
    ///            "type": "string"
    ///          },
    ///          "percentage": {
    ///            "description": "The discount to apply expressed as a
    /// percentage",
    ///            "examples": [
    ///              21
    ///            ],
    ///            "type": "integer",
    ///            "format": "int64"
    ///          }
    ///        }
    ///      }
    ///    },
    ///    "introduction": {
    ///      "description": "Comments printed on the Invoice (above the line
    /// items)",
    ///      "examples": [
    ///        "example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "invoice_date": {
    ///      "description": "Date of the Invoice (determines the VAT period)",
    ///      "examples": [
    ///        "2020-02-23"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "label_ids": {
    ///      "description": "An array of label ids for
    /// example['e508ba44-f8a9-4aa9-b4e8-8d071a3454c4',
    /// 'c2ea9b6d-dc5f-4af0-b1ec-46daa4d7a37b']",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "line_items": {
    ///      "description": "The line items of an Invoice",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "amount",
    ///          "description",
    ///          "quantity",
    ///          "vat"
    ///        ],
    ///        "properties": {
    ///          "amount": {
    ///            "$ref":
    /// "#/components/schemas/Jortt_V2_Shared_Entities_Amount"
    ///          },
    ///          "description": {
    ///            "description": "Description of the line item",
    ///            "examples": [
    ///              "this is a description example"
    ///            ],
    ///            "type": "string"
    ///          },
    ///          "ledger_account_id": {
    ///            "description": "Resource identifier (UUID) of the Ledger
    /// Account for this line_item",
    ///            "examples": [
    ///              "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///            ],
    ///            "type": "string"
    ///          },
    ///          "quantity": {
    ///            "$ref":
    /// "#/components/schemas/Jortt_V2_Shared_Entities_Amount"
    ///          },
    ///          "vat": {
    ///            "$ref": "#/components/schemas/Jortt_V2_Shared_Entities_Vat"
    ///          }
    ///        }
    ///      }
    ///    },
    ///    "net_amounts": {
    ///      "description": "Whether or not VAT is included in the
    /// `amount_per_unit` in the line item (this is typically used
    /// when\ninvoicing a private person rather than a company)\n",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "payment_method": {
    ///      "description": "How the Invoice can be paid. Determines the payment instructions printed on the Invoice. Choose from:\n  - `already_paid` when the Invoice has already been paid. No payment instructions will be printed on the Invoice.\n  - `pay_later` will print payment instructions on the Invoice.\n  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com). Only for Jortt Plus users.\n\nThe default is `pay_later`.\n",
    ///      "examples": [
    ///        "pay_later"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "pay_later",
    ///        "direct_debit",
    ///        "already_paid"
    ///      ]
    ///    },
    ///    "payment_term": {
    ///      "description": "Optional payment term for the Invoice. Defaults to
    /// the following first present value:\n  - The `payment_term` configured on
    /// the Customer (referenced by the `customer_id` param).\n  - The
    /// `payment_term` configured on the Organization (referenced by the
    /// `access_token`).\n  - The global default payment term (30 days).\n",
    ///      "examples": [
    ///        14
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "reference": {
    ///      "description": "Custom reference (for example an order ID)",
    ///      "examples": [
    ///        "123"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "remarks": {
    ///      "description": "Remarks printed on the Invoice (under the line
    /// items)",
    ///      "examples": [
    ///        "example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "send_method": {
    ///      "description": "How the Invoice should be sent",
    ///      "examples": [
    ///        "email"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "email",
    ///        "peppol",
    ///        "self"
    ///      ]
    ///    },
    ///    "sold_via_platform": {
    ///      "description": "Whether or not an Invoice is marked as having goods
    /// that are sold via a platform such as Amazon",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "tradename_id": {
    ///      "description": "The ID of the Tradename used for this Invoice. It
    /// should a resource identifier (UUID). If not set the default Organization
    /// will be used.\n",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CreateInvoiceV2 {
        ///Resource identifier (UUID)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub customer_id: ::std::option::Option<::std::string::String>,
        ///Determines the profit and loss period start date of this Invoice. If
        /// `delivery_period_end` is not present the period is one month.
        /// **Required** if `delivery_period_end` is present.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub delivery_period: ::std::option::Option<::chrono::naive::NaiveDate>,
        ///Determines the profit and loss period end date of this Invoice
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub delivery_period_end: ::std::option::Option<::chrono::naive::NaiveDate>,
        ///Discounts applied to the invoice
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub discounts: ::std::vec::Vec<CreateInvoiceV2DiscountsItem>,
        ///Comments printed on the Invoice (above the line items)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub introduction: ::std::option::Option<::std::string::String>,
        ///Date of the Invoice (determines the VAT period)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub invoice_date: ::std::option::Option<::chrono::naive::NaiveDate>,
        ///An array of label ids for
        /// example['e508ba44-f8a9-4aa9-b4e8-8d071a3454c4',
        /// 'c2ea9b6d-dc5f-4af0-b1ec-46daa4d7a37b']
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub label_ids: ::std::vec::Vec<::std::string::String>,
        ///The line items of an Invoice
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub line_items: ::std::vec::Vec<CreateInvoiceV2LineItemsItem>,
        ///Whether or not VAT is included in the `amount_per_unit` in the line
        /// item (this is typically used when invoicing a private person
        /// rather than a company)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub net_amounts: ::std::option::Option<bool>,
        ///How the Invoice can be paid. Determines the payment instructions
        /// printed on the Invoice. Choose from:
        ///  - `already_paid` when the Invoice has already been paid. No payment
        ///    instructions will be printed on the Invoice.
        ///  - `pay_later` will print payment instructions on the Invoice.
        ///  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com).
        ///    Only for Jortt Plus users.
        ///
        ///The default is `pay_later`.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub payment_method: ::std::option::Option<CreateInvoiceV2PaymentMethod>,
        ///Optional payment term for the Invoice. Defaults to the following
        /// first present value:
        ///  - The `payment_term` configured on the Customer (referenced by the
        ///    `customer_id` param).
        ///  - The `payment_term` configured on the Organization (referenced by
        ///    the `access_token`).
        ///  - The global default payment term (30 days).
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub payment_term: ::std::option::Option<i32>,
        ///Custom reference (for example an order ID)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reference: ::std::option::Option<::std::string::String>,
        ///Remarks printed on the Invoice (under the line items)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub remarks: ::std::option::Option<::std::string::String>,
        ///How the Invoice should be sent
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub send_method: ::std::option::Option<CreateInvoiceV2SendMethod>,
        ///Whether or not an Invoice is marked as having goods that are sold
        /// via a platform such as Amazon
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub sold_via_platform: ::std::option::Option<bool>,
        ///The ID of the Tradename used for this Invoice. It should a resource
        /// identifier (UUID). If not set the default Organization will be used.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tradename_id: ::std::option::Option<::std::string::String>,
    }

    impl ::std::convert::From<&CreateInvoiceV2> for CreateInvoiceV2 {
        fn from(value: &CreateInvoiceV2) -> Self {
            value.clone()
        }
    }

    impl ::std::default::Default for CreateInvoiceV2 {
        fn default() -> Self {
            Self {
                customer_id: Default::default(),
                delivery_period: Default::default(),
                delivery_period_end: Default::default(),
                discounts: Default::default(),
                introduction: Default::default(),
                invoice_date: Default::default(),
                label_ids: Default::default(),
                line_items: Default::default(),
                net_amounts: Default::default(),
                payment_method: Default::default(),
                payment_term: Default::default(),
                reference: Default::default(),
                remarks: Default::default(),
                send_method: Default::default(),
                sold_via_platform: Default::default(),
                tradename_id: Default::default(),
            }
        }
    }

    ///`CreateInvoiceV2DiscountsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "percentage"
    ///  ],
    ///  "properties": {
    ///    "description": {
    ///      "description": "Description of the discount",
    ///      "examples": [
    ///        "this is a description example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "percentage": {
    ///      "description": "The discount to apply expressed as a percentage",
    ///      "examples": [
    ///        21
    ///      ],
    ///      "type": "integer",
    ///      "format": "int64"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CreateInvoiceV2DiscountsItem {
        ///Description of the discount
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///The discount to apply expressed as a percentage
        pub percentage: i64,
    }

    impl ::std::convert::From<&CreateInvoiceV2DiscountsItem> for CreateInvoiceV2DiscountsItem {
        fn from(value: &CreateInvoiceV2DiscountsItem) -> Self {
            value.clone()
        }
    }

    ///`CreateInvoiceV2LineItemsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "amount",
    ///    "description",
    ///    "quantity",
    ///    "vat"
    ///  ],
    ///  "properties": {
    ///    "amount": {
    ///      "$ref": "#/components/schemas/Jortt_V2_Shared_Entities_Amount"
    ///    },
    ///    "description": {
    ///      "description": "Description of the line item",
    ///      "examples": [
    ///        "this is a description example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "ledger_account_id": {
    ///      "description": "Resource identifier (UUID) of the Ledger Account
    /// for this line_item",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "quantity": {
    ///      "$ref": "#/components/schemas/Jortt_V2_Shared_Entities_Amount"
    ///    },
    ///    "vat": {
    ///      "$ref": "#/components/schemas/Jortt_V2_Shared_Entities_Vat"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CreateInvoiceV2LineItemsItem {
        pub amount: JorttV2SharedEntitiesAmount,
        ///Description of the line item
        pub description: ::std::string::String,
        ///Resource identifier (UUID) of the Ledger Account for this line_item
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ledger_account_id: ::std::option::Option<::std::string::String>,
        pub quantity: JorttV2SharedEntitiesAmount,
        pub vat: JorttV2SharedEntitiesVat,
    }

    impl ::std::convert::From<&CreateInvoiceV2LineItemsItem> for CreateInvoiceV2LineItemsItem {
        fn from(value: &CreateInvoiceV2LineItemsItem) -> Self {
            value.clone()
        }
    }

    ///How the Invoice can be paid. Determines the payment instructions printed
    /// on the Invoice. Choose from:
    ///  - `already_paid` when the Invoice has already been paid. No payment
    ///    instructions will be printed on the Invoice.
    ///  - `pay_later` will print payment instructions on the Invoice.
    ///  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com).
    ///    Only for Jortt Plus users.
    ///
    ///The default is `pay_later`.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "How the Invoice can be paid. Determines the payment instructions printed on the Invoice. Choose from:\n  - `already_paid` when the Invoice has already been paid. No payment instructions will be printed on the Invoice.\n  - `pay_later` will print payment instructions on the Invoice.\n  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com). Only for Jortt Plus users.\n\nThe default is `pay_later`.\n",
    ///  "examples": [
    ///    "pay_later"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "pay_later",
    ///    "direct_debit",
    ///    "already_paid"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum CreateInvoiceV2PaymentMethod {
        #[serde(rename = "pay_later")]
        PayLater,
        #[serde(rename = "direct_debit")]
        DirectDebit,
        #[serde(rename = "already_paid")]
        AlreadyPaid,
    }

    impl ::std::convert::From<&Self> for CreateInvoiceV2PaymentMethod {
        fn from(value: &CreateInvoiceV2PaymentMethod) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for CreateInvoiceV2PaymentMethod {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::PayLater => f.write_str("pay_later"),
                Self::DirectDebit => f.write_str("direct_debit"),
                Self::AlreadyPaid => f.write_str("already_paid"),
            }
        }
    }

    impl ::std::str::FromStr for CreateInvoiceV2PaymentMethod {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "pay_later" => Ok(Self::PayLater),
                "direct_debit" => Ok(Self::DirectDebit),
                "already_paid" => Ok(Self::AlreadyPaid),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for CreateInvoiceV2PaymentMethod {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for CreateInvoiceV2PaymentMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for CreateInvoiceV2PaymentMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///How the Invoice should be sent
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "How the Invoice should be sent",
    ///  "examples": [
    ///    "email"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "email",
    ///    "peppol",
    ///    "self"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum CreateInvoiceV2SendMethod {
        #[serde(rename = "email")]
        Email,
        #[serde(rename = "peppol")]
        Peppol,
        #[serde(rename = "self")]
        Self_,
    }

    impl ::std::convert::From<&Self> for CreateInvoiceV2SendMethod {
        fn from(value: &CreateInvoiceV2SendMethod) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for CreateInvoiceV2SendMethod {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Email => f.write_str("email"),
                Self::Peppol => f.write_str("peppol"),
                Self::Self_ => f.write_str("self"),
            }
        }
    }

    impl ::std::str::FromStr for CreateInvoiceV2SendMethod {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "email" => Ok(Self::Email),
                "peppol" => Ok(Self::Peppol),
                "self" => Ok(Self::Self_),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for CreateInvoiceV2SendMethod {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for CreateInvoiceV2SendMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for CreateInvoiceV2SendMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///Create a label
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Create a label",
    ///  "type": "object",
    ///  "required": [
    ///    "description"
    ///  ],
    ///  "properties": {
    ///    "description": {
    ///      "description": "The description of a Label",
    ///      "examples": [
    ///        "My Label"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CreateLabel {
        ///The description of a Label
        pub description: ::std::string::String,
    }

    impl ::std::convert::From<&CreateLabel> for CreateLabel {
        fn from(value: &CreateLabel) -> Self {
            value.clone()
        }
    }

    ///Create a Loonjournaalpost
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Create a Loonjournaalpost",
    ///  "type": "object",
    ///  "required": [
    ///    "period_date"
    ///  ],
    ///  "properties": {
    ///    "afdrachtvermindering_speur_en_ontwikkelingswerk": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "bruto_loon": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "declaraties_algemeen": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "declaraties_auto_en_transportkosten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "declaraties_kantoorkosten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "declaraties_lunch_en_diner_representatiekosten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "declaraties_reiskosten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "declaraties_verkoopkosten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "eindheffing_wkr": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "netto_inhoudingen": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "onbelaste_reiskostenvergoedingen": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "onbelaste_vergoedingen_gericht_vrijgesteld": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "onbelaste_vergoedingen_wkr": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "period_date": {
    ///      "description": "Date of the Loonjournaalpost period, must be the
    /// first day of the month",
    ///      "examples": [
    ///        "2023-10-01"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "reservering_eindejaarsuitkering": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "reservering_vakantiegeld": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "te_betalen_eindejaarsuitkering": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "te_betalen_loonbeslag": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "te_betalen_nettolonen": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "te_betalen_pensioenpremies": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "te_betalen_sociale_lasten_loonbelasting": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "te_betalen_vakantiegeld": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "werkgeversdeel_pensioenkosten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "werkgeversdeel_sociale_lasten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CreateLoonjournaalpost {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub afdrachtvermindering_speur_en_ontwikkelingswerk:
            ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub bruto_loon: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub declaraties_algemeen: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub declaraties_auto_en_transportkosten: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub declaraties_kantoorkosten: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub declaraties_lunch_en_diner_representatiekosten:
            ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub declaraties_reiskosten: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub declaraties_verkoopkosten: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub eindheffing_wkr: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub netto_inhoudingen: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub onbelaste_reiskostenvergoedingen: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub onbelaste_vergoedingen_gericht_vrijgesteld:
            ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub onbelaste_vergoedingen_wkr: ::std::option::Option<JorttV1EntitiesAmount>,
        ///Date of the Loonjournaalpost period, must be the first day of the
        /// month
        pub period_date: ::chrono::naive::NaiveDate,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reservering_eindejaarsuitkering: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reservering_vakantiegeld: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub te_betalen_eindejaarsuitkering: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub te_betalen_loonbeslag: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub te_betalen_nettolonen: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub te_betalen_pensioenpremies: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub te_betalen_sociale_lasten_loonbelasting: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub te_betalen_vakantiegeld: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub werkgeversdeel_pensioenkosten: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub werkgeversdeel_sociale_lasten: ::std::option::Option<JorttV1EntitiesAmount>,
    }

    impl ::std::convert::From<&CreateLoonjournaalpost> for CreateLoonjournaalpost {
        fn from(value: &CreateLoonjournaalpost) -> Self {
            value.clone()
        }
    }

    ///Creates a Project
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Creates a Project",
    ///  "type": "object",
    ///  "required": [
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "customer_id": {
    ///      "description": "Resource identifier (UUID) for the project
    /// customer. Required if `is_internal` is false.\n",
    ///      "examples": [
    ///        "500fda8f-2c95-46b7-983b-f12df4f75b21"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "default_hourly_rate": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "default_registration_description": {
    ///      "description": "A string that can be used to prefill project
    /// registrations.\n",
    ///      "examples": [
    ///        "This project is fun"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "description": {
    ///      "description": "A string describing the project.\n",
    ///      "examples": [
    ///        "This project is fun"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "is_internal": {
    ///      "description": "Whether or not the project is an internal project.
    /// Internal projects are not attributed to customer.\n",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "name": {
    ///      "description": "The name of the project.\n",
    ///      "examples": [
    ///        "Jortt Logo Design"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "reference": {
    ///      "description": "Custom reference (for example an order ID)",
    ///      "examples": [
    ///        "123"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct CreateProject {
        ///Resource identifier (UUID) for the project customer. Required if
        /// `is_internal` is false.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub customer_id: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub default_hourly_rate: ::std::option::Option<JorttV1EntitiesAmount>,
        ///A string that can be used to prefill project registrations.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub default_registration_description: ::std::option::Option<::std::string::String>,
        ///A string describing the project.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///Whether or not the project is an internal project. Internal projects
        /// are not attributed to customer.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_internal: ::std::option::Option<bool>,
        ///The name of the project.
        pub name: ::std::string::String,
        ///Custom reference (for example an order ID)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reference: ::std::option::Option<::std::string::String>,
    }

    impl ::std::convert::From<&CreateProject> for CreateProject {
        fn from(value: &CreateProject) -> Self {
            value.clone()
        }
    }

    ///Edits an Invoice
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Edits an Invoice",
    ///  "type": "object",
    ///  "properties": {
    ///    "customer_id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "delivery_period": {
    ///      "description": "Determines the profit and loss period start date of
    /// this Invoice. If `delivery_period_end` is not present the period is one
    /// month. **Required** if `delivery_period_end` is present.\n",
    ///      "examples": [
    ///        "2020-02-01"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "delivery_period_end": {
    ///      "description": "Determines the profit and loss period end date of
    /// this Invoice",
    ///      "examples": [
    ///        "2020-02-01"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "discounts": {
    ///      "description": "Discounts applied to the invoice",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "percentage"
    ///        ],
    ///        "properties": {
    ///          "description": {
    ///            "description": "Description of the discount",
    ///            "examples": [
    ///              "this is a description example"
    ///            ],
    ///            "type": "string"
    ///          },
    ///          "percentage": {
    ///            "description": "The discount to apply expressed as a
    /// percentage",
    ///            "examples": [
    ///              21
    ///            ],
    ///            "type": "integer",
    ///            "format": "int64"
    ///          }
    ///        }
    ///      }
    ///    },
    ///    "introduction": {
    ///      "description": "Comments printed on the Invoice (above the line
    /// items)",
    ///      "examples": [
    ///        "example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "invoice_date": {
    ///      "description": "Date of the Invoice (determines the VAT period)",
    ///      "examples": [
    ///        "2020-02-23"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "invoice_marked_free_of_vat": {
    ///      "description": "Whether or not an Invoice is marked as having no
    /// VAT",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "label_ids": {
    ///      "description": "An array of label ids for
    /// example['e508ba44-f8a9-4aa9-b4e8-8d071a3454c4',
    /// 'c2ea9b6d-dc5f-4af0-b1ec-46daa4d7a37b']",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "line_items": {
    ///      "description": "The line items of an Invoice",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "properties": {
    ///          "amount_per_unit": {
    ///            "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///          },
    ///          "description": {
    ///            "description": "Description of the line item",
    ///            "examples": [
    ///              "this is a description example"
    ///            ],
    ///            "type": "string"
    ///          },
    ///          "ledger_account_id": {
    ///            "description": "Resource identifier (UUID) of the Ledger
    /// Account for this line_item",
    ///            "examples": [
    ///              "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///            ],
    ///            "type": "string"
    ///          },
    ///          "number_of_units": {
    ///            "description": "**Required**: Number of units of the line
    /// item as a string",
    ///            "examples": [
    ///              "3.14"
    ///            ],
    ///            "type": "string"
    ///          },
    ///          "units": {
    ///            "type": "string"
    ///          },
    ///          "vat": {
    ///            "description": "(**deprecated** in favour of
    /// `vat_percentage`) VAT percentage of the line item",
    ///            "examples": [
    ///              21
    ///            ],
    ///            "type": "integer",
    ///            "format": "int64"
    ///          },
    ///          "vat_percentage": {
    ///            "description": "**Required**: VAT percentage of the line item
    /// as a string",
    ///            "examples": [
    ///              "21.0"
    ///            ],
    ///            "type": "string"
    ///          }
    ///        }
    ///      }
    ///    },
    ///    "net_amounts": {
    ///      "description": "Whether or not VAT is included in the
    /// `amount_per_unit` in the line item (this is typically used
    /// when\ninvoicing a private person rather than a company)\n",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "payment_method": {
    ///      "description": "How the Invoice can be paid. Determines the payment instructions printed on the Invoice. Choose from:\n  - `already_paid` when the Invoice has already been paid. No payment instructions will be printed on the Invoice.\n  - `pay_later` will print payment instructions on the Invoice.\n  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com). Only for Jortt Plus users.\n\nThe default is `pay_later`.\n",
    ///      "examples": [
    ///        "pay_later"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "pay_later",
    ///        "direct_debit",
    ///        "already_paid"
    ///      ]
    ///    },
    ///    "payment_term": {
    ///      "description": "Optional payment term for the Invoice. Defaults to
    /// the following first present value:\n  - The `payment_term` configured on
    /// the Customer (referenced by the `customer_id` param).\n  - The
    /// `payment_term` configured on the Organization (referenced by the
    /// `access_token`).\n  - The global default payment term (30 days).\n",
    ///      "examples": [
    ///        14
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "reference": {
    ///      "description": "Custom reference (for example an order ID)",
    ///      "examples": [
    ///        "123"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "remarks": {
    ///      "description": "Remarks printed on the Invoice (under the line
    /// items)",
    ///      "examples": [
    ///        "example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "send_method": {
    ///      "description": "How the Invoice should be sent",
    ///      "examples": [
    ///        "email"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "email",
    ///        "peppol",
    ///        "self"
    ///      ]
    ///    },
    ///    "tradename_id": {
    ///      "description": "The ID of the Tradename used for this Invoice. It
    /// should a resource identifier (UUID). If not set the default Organization
    /// will be used.\n",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EditInvoice {
        ///Resource identifier (UUID)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub customer_id: ::std::option::Option<::std::string::String>,
        ///Determines the profit and loss period start date of this Invoice. If
        /// `delivery_period_end` is not present the period is one month.
        /// **Required** if `delivery_period_end` is present.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub delivery_period: ::std::option::Option<::chrono::naive::NaiveDate>,
        ///Determines the profit and loss period end date of this Invoice
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub delivery_period_end: ::std::option::Option<::chrono::naive::NaiveDate>,
        ///Discounts applied to the invoice
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub discounts: ::std::vec::Vec<EditInvoiceDiscountsItem>,
        ///Comments printed on the Invoice (above the line items)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub introduction: ::std::option::Option<::std::string::String>,
        ///Date of the Invoice (determines the VAT period)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub invoice_date: ::std::option::Option<::chrono::naive::NaiveDate>,
        ///Whether or not an Invoice is marked as having no VAT
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub invoice_marked_free_of_vat: ::std::option::Option<bool>,
        ///An array of label ids for
        /// example['e508ba44-f8a9-4aa9-b4e8-8d071a3454c4',
        /// 'c2ea9b6d-dc5f-4af0-b1ec-46daa4d7a37b']
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub label_ids: ::std::vec::Vec<::std::string::String>,
        ///The line items of an Invoice
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub line_items: ::std::vec::Vec<EditInvoiceLineItemsItem>,
        ///Whether or not VAT is included in the `amount_per_unit` in the line
        /// item (this is typically used when invoicing a private person
        /// rather than a company)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub net_amounts: ::std::option::Option<bool>,
        ///How the Invoice can be paid. Determines the payment instructions
        /// printed on the Invoice. Choose from:
        ///  - `already_paid` when the Invoice has already been paid. No payment
        ///    instructions will be printed on the Invoice.
        ///  - `pay_later` will print payment instructions on the Invoice.
        ///  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com).
        ///    Only for Jortt Plus users.
        ///
        ///The default is `pay_later`.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub payment_method: ::std::option::Option<EditInvoicePaymentMethod>,
        ///Optional payment term for the Invoice. Defaults to the following
        /// first present value:
        ///  - The `payment_term` configured on the Customer (referenced by the
        ///    `customer_id` param).
        ///  - The `payment_term` configured on the Organization (referenced by
        ///    the `access_token`).
        ///  - The global default payment term (30 days).
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub payment_term: ::std::option::Option<i32>,
        ///Custom reference (for example an order ID)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reference: ::std::option::Option<::std::string::String>,
        ///Remarks printed on the Invoice (under the line items)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub remarks: ::std::option::Option<::std::string::String>,
        ///How the Invoice should be sent
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub send_method: ::std::option::Option<EditInvoiceSendMethod>,
        ///The ID of the Tradename used for this Invoice. It should a resource
        /// identifier (UUID). If not set the default Organization will be used.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tradename_id: ::std::option::Option<::std::string::String>,
    }

    impl ::std::convert::From<&EditInvoice> for EditInvoice {
        fn from(value: &EditInvoice) -> Self {
            value.clone()
        }
    }

    impl ::std::default::Default for EditInvoice {
        fn default() -> Self {
            Self {
                customer_id: Default::default(),
                delivery_period: Default::default(),
                delivery_period_end: Default::default(),
                discounts: Default::default(),
                introduction: Default::default(),
                invoice_date: Default::default(),
                invoice_marked_free_of_vat: Default::default(),
                label_ids: Default::default(),
                line_items: Default::default(),
                net_amounts: Default::default(),
                payment_method: Default::default(),
                payment_term: Default::default(),
                reference: Default::default(),
                remarks: Default::default(),
                send_method: Default::default(),
                tradename_id: Default::default(),
            }
        }
    }

    ///`EditInvoiceDiscountsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "percentage"
    ///  ],
    ///  "properties": {
    ///    "description": {
    ///      "description": "Description of the discount",
    ///      "examples": [
    ///        "this is a description example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "percentage": {
    ///      "description": "The discount to apply expressed as a percentage",
    ///      "examples": [
    ///        21
    ///      ],
    ///      "type": "integer",
    ///      "format": "int64"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EditInvoiceDiscountsItem {
        ///Description of the discount
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///The discount to apply expressed as a percentage
        pub percentage: i64,
    }

    impl ::std::convert::From<&EditInvoiceDiscountsItem> for EditInvoiceDiscountsItem {
        fn from(value: &EditInvoiceDiscountsItem) -> Self {
            value.clone()
        }
    }

    ///`EditInvoiceLineItemsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "amount_per_unit": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "description": {
    ///      "description": "Description of the line item",
    ///      "examples": [
    ///        "this is a description example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "ledger_account_id": {
    ///      "description": "Resource identifier (UUID) of the Ledger Account
    /// for this line_item",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "number_of_units": {
    ///      "description": "**Required**: Number of units of the line item as a
    /// string",
    ///      "examples": [
    ///        "3.14"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "units": {
    ///      "type": "string"
    ///    },
    ///    "vat": {
    ///      "description": "(**deprecated** in favour of `vat_percentage`) VAT
    /// percentage of the line item",
    ///      "examples": [
    ///        21
    ///      ],
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "vat_percentage": {
    ///      "description": "**Required**: VAT percentage of the line item as a
    /// string",
    ///      "examples": [
    ///        "21.0"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EditInvoiceLineItemsItem {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub amount_per_unit: ::std::option::Option<JorttV1EntitiesAmount>,
        ///Description of the line item
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///Resource identifier (UUID) of the Ledger Account for this line_item
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ledger_account_id: ::std::option::Option<::std::string::String>,
        ///**Required**: Number of units of the line item as a string
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub number_of_units: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub units: ::std::option::Option<::std::string::String>,
        ///(**deprecated** in favour of `vat_percentage`) VAT percentage of the
        /// line item
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub vat: ::std::option::Option<i64>,
        ///**Required**: VAT percentage of the line item as a string
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub vat_percentage: ::std::option::Option<::std::string::String>,
    }

    impl ::std::convert::From<&EditInvoiceLineItemsItem> for EditInvoiceLineItemsItem {
        fn from(value: &EditInvoiceLineItemsItem) -> Self {
            value.clone()
        }
    }

    impl ::std::default::Default for EditInvoiceLineItemsItem {
        fn default() -> Self {
            Self {
                amount_per_unit: Default::default(),
                description: Default::default(),
                ledger_account_id: Default::default(),
                number_of_units: Default::default(),
                units: Default::default(),
                vat: Default::default(),
                vat_percentage: Default::default(),
            }
        }
    }

    ///How the Invoice can be paid. Determines the payment instructions printed
    /// on the Invoice. Choose from:
    ///  - `already_paid` when the Invoice has already been paid. No payment
    ///    instructions will be printed on the Invoice.
    ///  - `pay_later` will print payment instructions on the Invoice.
    ///  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com).
    ///    Only for Jortt Plus users.
    ///
    ///The default is `pay_later`.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "How the Invoice can be paid. Determines the payment instructions printed on the Invoice. Choose from:\n  - `already_paid` when the Invoice has already been paid. No payment instructions will be printed on the Invoice.\n  - `pay_later` will print payment instructions on the Invoice.\n  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com). Only for Jortt Plus users.\n\nThe default is `pay_later`.\n",
    ///  "examples": [
    ///    "pay_later"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "pay_later",
    ///    "direct_debit",
    ///    "already_paid"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum EditInvoicePaymentMethod {
        #[serde(rename = "pay_later")]
        PayLater,
        #[serde(rename = "direct_debit")]
        DirectDebit,
        #[serde(rename = "already_paid")]
        AlreadyPaid,
    }

    impl ::std::convert::From<&Self> for EditInvoicePaymentMethod {
        fn from(value: &EditInvoicePaymentMethod) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for EditInvoicePaymentMethod {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::PayLater => f.write_str("pay_later"),
                Self::DirectDebit => f.write_str("direct_debit"),
                Self::AlreadyPaid => f.write_str("already_paid"),
            }
        }
    }

    impl ::std::str::FromStr for EditInvoicePaymentMethod {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "pay_later" => Ok(Self::PayLater),
                "direct_debit" => Ok(Self::DirectDebit),
                "already_paid" => Ok(Self::AlreadyPaid),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for EditInvoicePaymentMethod {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EditInvoicePaymentMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EditInvoicePaymentMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///How the Invoice should be sent
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "How the Invoice should be sent",
    ///  "examples": [
    ///    "email"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "email",
    ///    "peppol",
    ///    "self"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum EditInvoiceSendMethod {
        #[serde(rename = "email")]
        Email,
        #[serde(rename = "peppol")]
        Peppol,
        #[serde(rename = "self")]
        Self_,
    }

    impl ::std::convert::From<&Self> for EditInvoiceSendMethod {
        fn from(value: &EditInvoiceSendMethod) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for EditInvoiceSendMethod {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Email => f.write_str("email"),
                Self::Peppol => f.write_str("peppol"),
                Self::Self_ => f.write_str("self"),
            }
        }
    }

    impl ::std::str::FromStr for EditInvoiceSendMethod {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "email" => Ok(Self::Email),
                "peppol" => Ok(Self::Peppol),
                "self" => Ok(Self::Self_),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for EditInvoiceSendMethod {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EditInvoiceSendMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EditInvoiceSendMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///Edits an Invoice V2
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Edits an Invoice V2",
    ///  "type": "object",
    ///  "properties": {
    ///    "customer_id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "delivery_period": {
    ///      "description": "Determines the profit and loss period start date of
    /// this Invoice. If `delivery_period_end` is not present the period is one
    /// month. **Required** if `delivery_period_end` is present.\n",
    ///      "examples": [
    ///        "2020-02-01"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "delivery_period_end": {
    ///      "description": "Determines the profit and loss period end date of
    /// this Invoice",
    ///      "examples": [
    ///        "2020-02-01"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "discounts": {
    ///      "description": "Discounts applied to the invoice",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "required": [
    ///          "percentage"
    ///        ],
    ///        "properties": {
    ///          "description": {
    ///            "description": "Description of the discount",
    ///            "examples": [
    ///              "this is a description example"
    ///            ],
    ///            "type": "string"
    ///          },
    ///          "percentage": {
    ///            "description": "The discount to apply expressed as a
    /// percentage",
    ///            "examples": [
    ///              21
    ///            ],
    ///            "type": "integer",
    ///            "format": "int64"
    ///          }
    ///        }
    ///      }
    ///    },
    ///    "introduction": {
    ///      "description": "Comments printed on the Invoice (above the line
    /// items)",
    ///      "examples": [
    ///        "example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "invoice_date": {
    ///      "description": "Date of the Invoice (determines the VAT period)",
    ///      "examples": [
    ///        "2020-02-23"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "label_ids": {
    ///      "description": "An array of label ids for
    /// example['e508ba44-f8a9-4aa9-b4e8-8d071a3454c4',
    /// 'c2ea9b6d-dc5f-4af0-b1ec-46daa4d7a37b']",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "line_items": {
    ///      "description": "The line items of an Invoice",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "object",
    ///        "properties": {
    ///          "amount": {
    ///            "$ref":
    /// "#/components/schemas/Jortt_V2_Shared_Entities_Amount"
    ///          },
    ///          "description": {
    ///            "description": "Description of the line item",
    ///            "examples": [
    ///              "this is a description example"
    ///            ],
    ///            "type": "string"
    ///          },
    ///          "ledger_account_id": {
    ///            "description": "Resource identifier (UUID) of the Ledger
    /// Account for this line_item",
    ///            "examples": [
    ///              "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///            ],
    ///            "type": "string"
    ///          },
    ///          "quantity": {
    ///            "$ref":
    /// "#/components/schemas/Jortt_V2_Shared_Entities_Amount"
    ///          },
    ///          "vat": {
    ///            "$ref": "#/components/schemas/Jortt_V2_Shared_Entities_Vat"
    ///          }
    ///        }
    ///      }
    ///    },
    ///    "net_amounts": {
    ///      "description": "Whether or not VAT is included in the
    /// `amount_per_unit` in the line item (this is typically used
    /// when\ninvoicing a private person rather than a company)\n",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "payment_method": {
    ///      "description": "How the Invoice can be paid. Determines the payment instructions printed on the Invoice. Choose from:\n  - `already_paid` when the Invoice has already been paid. No payment instructions will be printed on the Invoice.\n  - `pay_later` will print payment instructions on the Invoice.\n  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com). Only for Jortt Plus users.\n\nThe default is `pay_later`.\n",
    ///      "examples": [
    ///        "pay_later"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "pay_later",
    ///        "direct_debit",
    ///        "already_paid"
    ///      ]
    ///    },
    ///    "payment_term": {
    ///      "description": "Optional payment term for the Invoice. Defaults to
    /// the following first present value:\n  - The `payment_term` configured on
    /// the Customer (referenced by the `customer_id` param).\n  - The
    /// `payment_term` configured on the Organization (referenced by the
    /// `access_token`).\n  - The global default payment term (30 days).\n",
    ///      "examples": [
    ///        14
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "reference": {
    ///      "description": "Custom reference (for example an order ID)",
    ///      "examples": [
    ///        "123"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "remarks": {
    ///      "description": "Remarks printed on the Invoice (under the line
    /// items)",
    ///      "examples": [
    ///        "example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "send_method": {
    ///      "description": "How the Invoice should be sent",
    ///      "examples": [
    ///        "email"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "email",
    ///        "peppol",
    ///        "self"
    ///      ]
    ///    },
    ///    "tradename_id": {
    ///      "description": "The ID of the Tradename used for this Invoice. It
    /// should a resource identifier (UUID). If not set the default Organization
    /// will be used.\n",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EditInvoiceV2 {
        ///Resource identifier (UUID)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub customer_id: ::std::option::Option<::std::string::String>,
        ///Determines the profit and loss period start date of this Invoice. If
        /// `delivery_period_end` is not present the period is one month.
        /// **Required** if `delivery_period_end` is present.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub delivery_period: ::std::option::Option<::chrono::naive::NaiveDate>,
        ///Determines the profit and loss period end date of this Invoice
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub delivery_period_end: ::std::option::Option<::chrono::naive::NaiveDate>,
        ///Discounts applied to the invoice
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub discounts: ::std::vec::Vec<EditInvoiceV2DiscountsItem>,
        ///Comments printed on the Invoice (above the line items)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub introduction: ::std::option::Option<::std::string::String>,
        ///Date of the Invoice (determines the VAT period)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub invoice_date: ::std::option::Option<::chrono::naive::NaiveDate>,
        ///An array of label ids for
        /// example['e508ba44-f8a9-4aa9-b4e8-8d071a3454c4',
        /// 'c2ea9b6d-dc5f-4af0-b1ec-46daa4d7a37b']
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub label_ids: ::std::vec::Vec<::std::string::String>,
        ///The line items of an Invoice
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub line_items: ::std::vec::Vec<EditInvoiceV2LineItemsItem>,
        ///Whether or not VAT is included in the `amount_per_unit` in the line
        /// item (this is typically used when invoicing a private person
        /// rather than a company)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub net_amounts: ::std::option::Option<bool>,
        ///How the Invoice can be paid. Determines the payment instructions
        /// printed on the Invoice. Choose from:
        ///  - `already_paid` when the Invoice has already been paid. No payment
        ///    instructions will be printed on the Invoice.
        ///  - `pay_later` will print payment instructions on the Invoice.
        ///  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com).
        ///    Only for Jortt Plus users.
        ///
        ///The default is `pay_later`.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub payment_method: ::std::option::Option<EditInvoiceV2PaymentMethod>,
        ///Optional payment term for the Invoice. Defaults to the following
        /// first present value:
        ///  - The `payment_term` configured on the Customer (referenced by the
        ///    `customer_id` param).
        ///  - The `payment_term` configured on the Organization (referenced by
        ///    the `access_token`).
        ///  - The global default payment term (30 days).
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub payment_term: ::std::option::Option<i32>,
        ///Custom reference (for example an order ID)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reference: ::std::option::Option<::std::string::String>,
        ///Remarks printed on the Invoice (under the line items)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub remarks: ::std::option::Option<::std::string::String>,
        ///How the Invoice should be sent
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub send_method: ::std::option::Option<EditInvoiceV2SendMethod>,
        ///The ID of the Tradename used for this Invoice. It should a resource
        /// identifier (UUID). If not set the default Organization will be used.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub tradename_id: ::std::option::Option<::std::string::String>,
    }

    impl ::std::convert::From<&EditInvoiceV2> for EditInvoiceV2 {
        fn from(value: &EditInvoiceV2) -> Self {
            value.clone()
        }
    }

    impl ::std::default::Default for EditInvoiceV2 {
        fn default() -> Self {
            Self {
                customer_id: Default::default(),
                delivery_period: Default::default(),
                delivery_period_end: Default::default(),
                discounts: Default::default(),
                introduction: Default::default(),
                invoice_date: Default::default(),
                label_ids: Default::default(),
                line_items: Default::default(),
                net_amounts: Default::default(),
                payment_method: Default::default(),
                payment_term: Default::default(),
                reference: Default::default(),
                remarks: Default::default(),
                send_method: Default::default(),
                tradename_id: Default::default(),
            }
        }
    }

    ///`EditInvoiceV2DiscountsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "percentage"
    ///  ],
    ///  "properties": {
    ///    "description": {
    ///      "description": "Description of the discount",
    ///      "examples": [
    ///        "this is a description example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "percentage": {
    ///      "description": "The discount to apply expressed as a percentage",
    ///      "examples": [
    ///        21
    ///      ],
    ///      "type": "integer",
    ///      "format": "int64"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EditInvoiceV2DiscountsItem {
        ///Description of the discount
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///The discount to apply expressed as a percentage
        pub percentage: i64,
    }

    impl ::std::convert::From<&EditInvoiceV2DiscountsItem> for EditInvoiceV2DiscountsItem {
        fn from(value: &EditInvoiceV2DiscountsItem) -> Self {
            value.clone()
        }
    }

    ///`EditInvoiceV2LineItemsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "properties": {
    ///    "amount": {
    ///      "$ref": "#/components/schemas/Jortt_V2_Shared_Entities_Amount"
    ///    },
    ///    "description": {
    ///      "description": "Description of the line item",
    ///      "examples": [
    ///        "this is a description example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "ledger_account_id": {
    ///      "description": "Resource identifier (UUID) of the Ledger Account
    /// for this line_item",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "quantity": {
    ///      "$ref": "#/components/schemas/Jortt_V2_Shared_Entities_Amount"
    ///    },
    ///    "vat": {
    ///      "$ref": "#/components/schemas/Jortt_V2_Shared_Entities_Vat"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct EditInvoiceV2LineItemsItem {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub amount: ::std::option::Option<JorttV2SharedEntitiesAmount>,
        ///Description of the line item
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///Resource identifier (UUID) of the Ledger Account for this line_item
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub ledger_account_id: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub quantity: ::std::option::Option<JorttV2SharedEntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub vat: ::std::option::Option<JorttV2SharedEntitiesVat>,
    }

    impl ::std::convert::From<&EditInvoiceV2LineItemsItem> for EditInvoiceV2LineItemsItem {
        fn from(value: &EditInvoiceV2LineItemsItem) -> Self {
            value.clone()
        }
    }

    impl ::std::default::Default for EditInvoiceV2LineItemsItem {
        fn default() -> Self {
            Self {
                amount: Default::default(),
                description: Default::default(),
                ledger_account_id: Default::default(),
                quantity: Default::default(),
                vat: Default::default(),
            }
        }
    }

    ///How the Invoice can be paid. Determines the payment instructions printed
    /// on the Invoice. Choose from:
    ///  - `already_paid` when the Invoice has already been paid. No payment
    ///    instructions will be printed on the Invoice.
    ///  - `pay_later` will print payment instructions on the Invoice.
    ///  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com).
    ///    Only for Jortt Plus users.
    ///
    ///The default is `pay_later`.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "How the Invoice can be paid. Determines the payment instructions printed on the Invoice. Choose from:\n  - `already_paid` when the Invoice has already been paid. No payment instructions will be printed on the Invoice.\n  - `pay_later` will print payment instructions on the Invoice.\n  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com). Only for Jortt Plus users.\n\nThe default is `pay_later`.\n",
    ///  "examples": [
    ///    "pay_later"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "pay_later",
    ///    "direct_debit",
    ///    "already_paid"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum EditInvoiceV2PaymentMethod {
        #[serde(rename = "pay_later")]
        PayLater,
        #[serde(rename = "direct_debit")]
        DirectDebit,
        #[serde(rename = "already_paid")]
        AlreadyPaid,
    }

    impl ::std::convert::From<&Self> for EditInvoiceV2PaymentMethod {
        fn from(value: &EditInvoiceV2PaymentMethod) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for EditInvoiceV2PaymentMethod {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::PayLater => f.write_str("pay_later"),
                Self::DirectDebit => f.write_str("direct_debit"),
                Self::AlreadyPaid => f.write_str("already_paid"),
            }
        }
    }

    impl ::std::str::FromStr for EditInvoiceV2PaymentMethod {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "pay_later" => Ok(Self::PayLater),
                "direct_debit" => Ok(Self::DirectDebit),
                "already_paid" => Ok(Self::AlreadyPaid),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for EditInvoiceV2PaymentMethod {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EditInvoiceV2PaymentMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EditInvoiceV2PaymentMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///How the Invoice should be sent
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "How the Invoice should be sent",
    ///  "examples": [
    ///    "email"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "email",
    ///    "peppol",
    ///    "self"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum EditInvoiceV2SendMethod {
        #[serde(rename = "email")]
        Email,
        #[serde(rename = "peppol")]
        Peppol,
        #[serde(rename = "self")]
        Self_,
    }

    impl ::std::convert::From<&Self> for EditInvoiceV2SendMethod {
        fn from(value: &EditInvoiceV2SendMethod) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for EditInvoiceV2SendMethod {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Email => f.write_str("email"),
                Self::Peppol => f.write_str("peppol"),
                Self::Self_ => f.write_str("self"),
            }
        }
    }

    impl ::std::str::FromStr for EditInvoiceV2SendMethod {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "email" => Ok(Self::Email),
                "peppol" => Ok(Self::Peppol),
                "self" => Ok(Self::Self_),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for EditInvoiceV2SendMethod {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for EditInvoiceV2SendMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for EditInvoiceV2SendMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///Creates an invoice based on project line items
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Creates an invoice based on project line items",
    ///  "type": "array",
    ///  "items": {
    ///    "type": "object",
    ///    "required": [
    ///      "line_item_ids"
    ///    ],
    ///    "properties": {
    ///      "days": {
    ///        "description": "An array of dates on which all invoiceable line
    /// items will be invoiced",
    ///        "type": "array",
    ///        "items": {
    ///          "type": "string",
    ///          "format": "date"
    ///        }
    ///      },
    ///      "line_item_ids": {
    ///        "description": "An array of line item ids to be invoiced",
    ///        "type": "array",
    ///        "items": {
    ///          "type": "string"
    ///        }
    ///      },
    ///      "months": {
    ///        "description": "An array of months for which all invoicable line
    /// items will be invoiced",
    ///        "type": "array",
    ///        "items": {
    ///          "type": "string",
    ///          "format": "date"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct InvoiceProject(pub ::std::vec::Vec<InvoiceProjectItem>);
    impl ::std::ops::Deref for InvoiceProject {
        type Target = ::std::vec::Vec<InvoiceProjectItem>;
        fn deref(&self) -> &::std::vec::Vec<InvoiceProjectItem> {
            &self.0
        }
    }

    impl ::std::convert::From<InvoiceProject> for ::std::vec::Vec<InvoiceProjectItem> {
        fn from(value: InvoiceProject) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<&InvoiceProject> for InvoiceProject {
        fn from(value: &InvoiceProject) -> Self {
            value.clone()
        }
    }

    impl ::std::convert::From<::std::vec::Vec<InvoiceProjectItem>> for InvoiceProject {
        fn from(value: ::std::vec::Vec<InvoiceProjectItem>) -> Self {
            Self(value)
        }
    }

    ///`InvoiceProjectItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "line_item_ids"
    ///  ],
    ///  "properties": {
    ///    "days": {
    ///      "description": "An array of dates on which all invoiceable line
    /// items will be invoiced",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "date"
    ///      }
    ///    },
    ///    "line_item_ids": {
    ///      "description": "An array of line item ids to be invoiced",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "months": {
    ///      "description": "An array of months for which all invoicable line
    /// items will be invoiced",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string",
    ///        "format": "date"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct InvoiceProjectItem {
        ///An array of dates on which all invoiceable line items will be
        /// invoiced
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub days: ::std::vec::Vec<::chrono::naive::NaiveDate>,
        ///An array of line item ids to be invoiced
        pub line_item_ids: ::std::vec::Vec<::std::string::String>,
        ///An array of months for which all invoicable line items will be
        /// invoiced
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub months: ::std::vec::Vec<::chrono::naive::NaiveDate>,
    }

    impl ::std::convert::From<&InvoiceProjectItem> for InvoiceProjectItem {
        fn from(value: &InvoiceProjectItem) -> Self {
            value.clone()
        }
    }

    ///`JorttSharedEntitiesError`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "code",
    ///    "details",
    ///    "key",
    ///    "message"
    ///  ],
    ///  "properties": {
    ///    "code": {
    ///      "description": "HTTP response status code of the error",
    ///      "examples": [
    ///        422
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32",
    ///      "enum": [
    ///        401,
    ///        404,
    ///        405,
    ///        409,
    ///        422,
    ///        429,
    ///        500,
    ///        503
    ///      ]
    ///    },
    ///    "details": {
    ///      "description": "A list of details for the error (can be empty)",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Jortt_Shared_Entities_ErrorDetail"
    ///      }
    ///    },
    ///    "key": {
    ///      "description": "A machine readable (and constant) key describing
    /// the error",
    ///      "examples": [
    ///        "params.invalid"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "access_token.invalid",
    ///        "access_token.expired",
    ///        "access_token.revoked",
    ///        "scopes.insufficient",
    ///        "organization.non_existing",
    ///        "organization.requires_mkb_plan",
    ///        "user.non_existing",
    ///        "user.invalid_credentials",
    ///        "two_factor_code.invalid",
    ///        "two_factor_code.missing_secret",
    ///        "endpoint.not_found",
    ///        "resource.not_found",
    ///        "resource.method_not_allowed",
    ///        "resource.conflict",
    ///        "params.invalid",
    ///        "params.invalid_format",
    ///        "params.invalid_encoding",
    ///        "operation.invalid",
    ///        "request.throttled",
    ///        "server.internal_error",
    ///        "server.maintenance",
    ///        "integration.outage"
    ///      ]
    ///    },
    ///    "message": {
    ///      "description": "A human readable message describing the error",
    ///      "examples": [
    ///        "The parameters are invalid (either missing, not of the correct
    /// type or incorrect format)."
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttSharedEntitiesError {
        ///HTTP response status code of the error
        pub code: JorttSharedEntitiesErrorCode,
        ///A list of details for the error (can be empty)
        pub details: ::std::vec::Vec<JorttSharedEntitiesErrorDetail>,
        ///A machine readable (and constant) key describing the error
        pub key: JorttSharedEntitiesErrorKey,
        ///A human readable message describing the error
        pub message: ::std::string::String,
    }

    impl ::std::convert::From<&JorttSharedEntitiesError> for JorttSharedEntitiesError {
        fn from(value: &JorttSharedEntitiesError) -> Self {
            value.clone()
        }
    }

    ///HTTP response status code of the error
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "HTTP response status code of the error",
    ///  "examples": [
    ///    422
    ///  ],
    ///  "type": "integer",
    ///  "format": "int32",
    ///  "enum": [
    ///    401,
    ///    404,
    ///    405,
    ///    409,
    ///    422,
    ///    429,
    ///    500,
    ///    503
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct JorttSharedEntitiesErrorCode(i32);
    impl ::std::ops::Deref for JorttSharedEntitiesErrorCode {
        type Target = i32;
        fn deref(&self) -> &i32 {
            &self.0
        }
    }

    impl ::std::convert::From<JorttSharedEntitiesErrorCode> for i32 {
        fn from(value: JorttSharedEntitiesErrorCode) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<&JorttSharedEntitiesErrorCode> for JorttSharedEntitiesErrorCode {
        fn from(value: &JorttSharedEntitiesErrorCode) -> Self {
            value.clone()
        }
    }

    impl ::std::convert::TryFrom<i32> for JorttSharedEntitiesErrorCode {
        type Error = self::error::ConversionError;
        fn try_from(value: i32) -> ::std::result::Result<Self, self::error::ConversionError> {
            if ![
                401_i32, 404_i32, 405_i32, 409_i32, 422_i32, 429_i32, 500_i32, 503_i32,
            ]
            .contains(&value)
            {
                Err("invalid value".into())
            } else {
                Ok(Self(value))
            }
        }
    }

    impl<'de> ::serde::Deserialize<'de> for JorttSharedEntitiesErrorCode {
        fn deserialize<D>(deserializer: D) -> ::std::result::Result<Self, D::Error>
        where
            D: ::serde::Deserializer<'de>,
        {
            Self::try_from(<i32>::deserialize(deserializer)?)
                .map_err(|e| <D::Error as ::serde::de::Error>::custom(e.to_string()))
        }
    }

    ///`JorttSharedEntitiesErrorDetail`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "key",
    ///    "message",
    ///    "param"
    ///  ],
    ///  "properties": {
    ///    "key": {
    ///      "description": "A machine readable (and constant) key describing
    /// the error detail",
    ///      "examples": [
    ///        "is_missing"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "message": {
    ///      "description": "A human readable message describing the error
    /// detail",
    ///      "examples": [
    ///        "is missing"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "param": {
    ///      "description": "The path of the param that is faulty (can be
    /// absent)",
    ///      "examples": [
    ///        "customer_id"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttSharedEntitiesErrorDetail {
        ///A machine readable (and constant) key describing the error detail
        pub key: ::std::string::String,
        ///A human readable message describing the error detail
        pub message: ::std::string::String,
        ///The path of the param that is faulty (can be absent)
        pub param: ::std::string::String,
    }

    impl ::std::convert::From<&JorttSharedEntitiesErrorDetail> for JorttSharedEntitiesErrorDetail {
        fn from(value: &JorttSharedEntitiesErrorDetail) -> Self {
            value.clone()
        }
    }

    ///A machine readable (and constant) key describing the error
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "A machine readable (and constant) key describing the
    /// error",
    ///  "examples": [
    ///    "params.invalid"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "access_token.invalid",
    ///    "access_token.expired",
    ///    "access_token.revoked",
    ///    "scopes.insufficient",
    ///    "organization.non_existing",
    ///    "organization.requires_mkb_plan",
    ///    "user.non_existing",
    ///    "user.invalid_credentials",
    ///    "two_factor_code.invalid",
    ///    "two_factor_code.missing_secret",
    ///    "endpoint.not_found",
    ///    "resource.not_found",
    ///    "resource.method_not_allowed",
    ///    "resource.conflict",
    ///    "params.invalid",
    ///    "params.invalid_format",
    ///    "params.invalid_encoding",
    ///    "operation.invalid",
    ///    "request.throttled",
    ///    "server.internal_error",
    ///    "server.maintenance",
    ///    "integration.outage"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum JorttSharedEntitiesErrorKey {
        #[serde(rename = "access_token.invalid")]
        AccessTokenInvalid,
        #[serde(rename = "access_token.expired")]
        AccessTokenExpired,
        #[serde(rename = "access_token.revoked")]
        AccessTokenRevoked,
        #[serde(rename = "scopes.insufficient")]
        ScopesInsufficient,
        #[serde(rename = "organization.non_existing")]
        OrganizationNonExisting,
        #[serde(rename = "organization.requires_mkb_plan")]
        OrganizationRequiresMkbPlan,
        #[serde(rename = "user.non_existing")]
        UserNonExisting,
        #[serde(rename = "user.invalid_credentials")]
        UserInvalidCredentials,
        #[serde(rename = "two_factor_code.invalid")]
        TwoFactorCodeInvalid,
        #[serde(rename = "two_factor_code.missing_secret")]
        TwoFactorCodeMissingSecret,
        #[serde(rename = "endpoint.not_found")]
        EndpointNotFound,
        #[serde(rename = "resource.not_found")]
        ResourceNotFound,
        #[serde(rename = "resource.method_not_allowed")]
        ResourceMethodNotAllowed,
        #[serde(rename = "resource.conflict")]
        ResourceConflict,
        #[serde(rename = "params.invalid")]
        ParamsInvalid,
        #[serde(rename = "params.invalid_format")]
        ParamsInvalidFormat,
        #[serde(rename = "params.invalid_encoding")]
        ParamsInvalidEncoding,
        #[serde(rename = "operation.invalid")]
        OperationInvalid,
        #[serde(rename = "request.throttled")]
        RequestThrottled,
        #[serde(rename = "server.internal_error")]
        ServerInternalError,
        #[serde(rename = "server.maintenance")]
        ServerMaintenance,
        #[serde(rename = "integration.outage")]
        IntegrationOutage,
    }

    impl ::std::convert::From<&Self> for JorttSharedEntitiesErrorKey {
        fn from(value: &JorttSharedEntitiesErrorKey) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for JorttSharedEntitiesErrorKey {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::AccessTokenInvalid => f.write_str("access_token.invalid"),
                Self::AccessTokenExpired => f.write_str("access_token.expired"),
                Self::AccessTokenRevoked => f.write_str("access_token.revoked"),
                Self::ScopesInsufficient => f.write_str("scopes.insufficient"),
                Self::OrganizationNonExisting => f.write_str("organization.non_existing"),
                Self::OrganizationRequiresMkbPlan => f.write_str("organization.requires_mkb_plan"),
                Self::UserNonExisting => f.write_str("user.non_existing"),
                Self::UserInvalidCredentials => f.write_str("user.invalid_credentials"),
                Self::TwoFactorCodeInvalid => f.write_str("two_factor_code.invalid"),
                Self::TwoFactorCodeMissingSecret => f.write_str("two_factor_code.missing_secret"),
                Self::EndpointNotFound => f.write_str("endpoint.not_found"),
                Self::ResourceNotFound => f.write_str("resource.not_found"),
                Self::ResourceMethodNotAllowed => f.write_str("resource.method_not_allowed"),
                Self::ResourceConflict => f.write_str("resource.conflict"),
                Self::ParamsInvalid => f.write_str("params.invalid"),
                Self::ParamsInvalidFormat => f.write_str("params.invalid_format"),
                Self::ParamsInvalidEncoding => f.write_str("params.invalid_encoding"),
                Self::OperationInvalid => f.write_str("operation.invalid"),
                Self::RequestThrottled => f.write_str("request.throttled"),
                Self::ServerInternalError => f.write_str("server.internal_error"),
                Self::ServerMaintenance => f.write_str("server.maintenance"),
                Self::IntegrationOutage => f.write_str("integration.outage"),
            }
        }
    }

    impl ::std::str::FromStr for JorttSharedEntitiesErrorKey {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "access_token.invalid" => Ok(Self::AccessTokenInvalid),
                "access_token.expired" => Ok(Self::AccessTokenExpired),
                "access_token.revoked" => Ok(Self::AccessTokenRevoked),
                "scopes.insufficient" => Ok(Self::ScopesInsufficient),
                "organization.non_existing" => Ok(Self::OrganizationNonExisting),
                "organization.requires_mkb_plan" => Ok(Self::OrganizationRequiresMkbPlan),
                "user.non_existing" => Ok(Self::UserNonExisting),
                "user.invalid_credentials" => Ok(Self::UserInvalidCredentials),
                "two_factor_code.invalid" => Ok(Self::TwoFactorCodeInvalid),
                "two_factor_code.missing_secret" => Ok(Self::TwoFactorCodeMissingSecret),
                "endpoint.not_found" => Ok(Self::EndpointNotFound),
                "resource.not_found" => Ok(Self::ResourceNotFound),
                "resource.method_not_allowed" => Ok(Self::ResourceMethodNotAllowed),
                "resource.conflict" => Ok(Self::ResourceConflict),
                "params.invalid" => Ok(Self::ParamsInvalid),
                "params.invalid_format" => Ok(Self::ParamsInvalidFormat),
                "params.invalid_encoding" => Ok(Self::ParamsInvalidEncoding),
                "operation.invalid" => Ok(Self::OperationInvalid),
                "request.throttled" => Ok(Self::RequestThrottled),
                "server.internal_error" => Ok(Self::ServerInternalError),
                "server.maintenance" => Ok(Self::ServerMaintenance),
                "integration.outage" => Ok(Self::IntegrationOutage),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for JorttSharedEntitiesErrorKey {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for JorttSharedEntitiesErrorKey {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for JorttSharedEntitiesErrorKey {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///`JorttV1EntitiesAmount`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "currency",
    ///    "value"
    ///  ],
    ///  "properties": {
    ///    "currency": {
    ///      "description": "Currency of the line item",
    ///      "examples": [
    ///        "EUR"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "EUR"
    ///      ]
    ///    },
    ///    "value": {
    ///      "description": "Amount per unit of the line item",
    ///      "examples": [
    ///        365
    ///      ],
    ///      "type": "number",
    ///      "format": "double"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesAmount {
        ///Currency of the line item
        pub currency: JorttV1EntitiesAmountCurrency,
        pub value: f64,
    }

    impl ::std::convert::From<&JorttV1EntitiesAmount> for JorttV1EntitiesAmount {
        fn from(value: &JorttV1EntitiesAmount) -> Self {
            value.clone()
        }
    }

    ///Currency of the line item
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Currency of the line item",
    ///  "examples": [
    ///    "EUR"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "EUR"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum JorttV1EntitiesAmountCurrency {
        #[serde(rename = "EUR")]
        Eur,
    }

    impl ::std::convert::From<&Self> for JorttV1EntitiesAmountCurrency {
        fn from(value: &JorttV1EntitiesAmountCurrency) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for JorttV1EntitiesAmountCurrency {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Eur => f.write_str("EUR"),
            }
        }
    }

    impl ::std::str::FromStr for JorttV1EntitiesAmountCurrency {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "EUR" => Ok(Self::Eur),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for JorttV1EntitiesAmountCurrency {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for JorttV1EntitiesAmountCurrency {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for JorttV1EntitiesAmountCurrency {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///`JorttV1EntitiesBalanceSummary`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "balans_eigen_vermogen",
    ///    "balans_overige_passiva",
    ///    "balans_vaste_activa",
    ///    "balans_vlottende_activa"
    ///  ],
    ///  "properties": {
    ///    "balans_eigen_vermogen": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "balans_overige_passiva": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "balans_vaste_activa": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "balans_vlottende_activa": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesBalanceSummary {
        pub balans_eigen_vermogen: JorttV1EntitiesAmount,
        pub balans_overige_passiva: JorttV1EntitiesAmount,
        pub balans_vaste_activa: JorttV1EntitiesAmount,
        pub balans_vlottende_activa: JorttV1EntitiesAmount,
    }

    impl ::std::convert::From<&JorttV1EntitiesBalanceSummary> for JorttV1EntitiesBalanceSummary {
        fn from(value: &JorttV1EntitiesBalanceSummary) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesBankAccountSummary`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "archived",
    ///    "balance",
    ///    "bank",
    ///    "bank_account_id",
    ///    "description",
    ///    "iban"
    ///  ],
    ///  "properties": {
    ///    "archived": {
    ///      "description": "Whether or not the item has been archived.",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "balance": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "bank": {
    ///      "description": "The name of the bank at which the account is
    /// held.",
    ///      "examples": [
    ///        "Rabobank"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "bank_account_id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "description": {
    ///      "description": "The name of the bank at which the account is
    /// held.",
    ///      "examples": [
    ///        "User set description"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "iban": {
    ///      "description": "IBAN number of the account",
    ///      "examples": [
    ///        "NL10BANK 1234 5678 90"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesBankAccountSummary {
        ///Whether or not the item has been archived.
        pub archived: bool,
        pub balance: JorttV1EntitiesAmount,
        ///The name of the bank at which the account is held.
        pub bank: ::std::string::String,
        ///Resource identifier (UUID)
        pub bank_account_id: ::std::string::String,
        ///The name of the bank at which the account is held.
        pub description: ::std::string::String,
        ///IBAN number of the account
        pub iban: ::std::string::String,
    }

    impl ::std::convert::From<&JorttV1EntitiesBankAccountSummary>
        for JorttV1EntitiesBankAccountSummary
    {
        fn from(value: &JorttV1EntitiesBankAccountSummary) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesBtwSummary`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "period_indicator",
    ///    "total_vat"
    ///  ],
    ///  "properties": {
    ///    "period_indicator": {
    ///      "description": "String indicating the BTW period, changes based on
    /// btw interval as set per organization.",
    ///      "examples": [
    ///        ""
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "total_vat": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesBtwSummary {
        ///String indicating the BTW period, changes based on btw interval as
        /// set per organization.
        pub period_indicator: ::std::string::String,
        pub total_vat: JorttV1EntitiesAmount,
    }

    impl ::std::convert::From<&JorttV1EntitiesBtwSummary> for JorttV1EntitiesBtwSummary {
        fn from(value: &JorttV1EntitiesBtwSummary) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesCashAndBankSummary`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "bank_accounts",
    ///    "has_mollie",
    ///    "kas",
    ///    "liquid_assets"
    ///  ],
    ///  "properties": {
    ///    "bank_accounts": {
    ///      "description": "A list of summarized bank account information for
    /// the organization's bank accounts.",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref":
    /// "#/components/schemas/Jortt_V1_Entities_BankAccountSummary"
    ///      }
    ///    },
    ///    "has_mollie": {
    ///      "description": "Whether or not the organization has an active
    /// mollie integration.",
    ///      "type": "boolean"
    ///    },
    ///    "kas": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_CashSummary"
    ///    },
    ///    "liquid_assets": {
    ///      "description": "A list of summarized liquid asset details for the
    /// organization's liquid assets.",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref":
    /// "#/components/schemas/Jortt_V1_Entities_LiquidAssetSummary"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesCashAndBankSummary {
        ///A list of summarized bank account information for the organization's
        /// bank accounts.
        pub bank_accounts: ::std::vec::Vec<JorttV1EntitiesBankAccountSummary>,
        ///Whether or not the organization has an active mollie integration.
        pub has_mollie: bool,
        pub kas: JorttV1EntitiesCashSummary,
        ///A list of summarized liquid asset details for the organization's
        /// liquid assets.
        pub liquid_assets: ::std::vec::Vec<JorttV1EntitiesLiquidAssetSummary>,
    }

    impl ::std::convert::From<&JorttV1EntitiesCashAndBankSummary>
        for JorttV1EntitiesCashAndBankSummary
    {
        fn from(value: &JorttV1EntitiesCashAndBankSummary) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesCashSummary`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "balance"
    ///  ],
    ///  "properties": {
    ///    "balance": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesCashSummary {
        pub balance: JorttV1EntitiesAmount,
    }

    impl ::std::convert::From<&JorttV1EntitiesCashSummary> for JorttV1EntitiesCashSummary {
        fn from(value: &JorttV1EntitiesCashSummary) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesCustomer`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "additional_information",
    ///    "address_city",
    ///    "address_country_code",
    ///    "address_country_name",
    ///    "address_extra_information",
    ///    "address_postal_code",
    ///    "address_street",
    ///    "archived",
    ///    "attn",
    ///    "cc_emails",
    ///    "citizen_service_number",
    ///    "coc_number",
    ///    "customer_name",
    ///    "date_of_birth",
    ///    "default_discount_description",
    ///    "default_discount_percentage",
    ///    "default_label_id",
    ///    "default_ledger_account_id",
    ///    "email",
    ///    "email_salutation",
    ///    "first_name",
    ///    "id",
    ///    "initials",
    ///    "invoice_language",
    ///    "is_private",
    ///    "last_name",
    ///    "mollie_customer_id",
    ///    "mollie_direct_debit_status",
    ///    "mollie_mandate_id",
    ///    "payment_method_invoice",
    ///    "payment_term",
    ///    "peppol_identifier",
    ///    "peppol_scheme_code",
    ///    "phonenumber",
    ///    "reference",
    ///    "shift_vat",
    ///    "vat_number",
    ///    "website"
    ///  ],
    ///  "properties": {
    ///    "additional_information": {
    ///      "description": "Extra Customer information",
    ///      "examples": [
    ///        "this is extra info"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_city": {
    ///      "description": "City of the address of a Customer (required when
    /// `is_private` is `false`)",
    ///      "examples": [
    ///        "Amsterdam"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_country_code": {
    ///      "description": "Country code of a Customer in [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2)\nformat (required when `is_private` is `false`, defaults to `NL`)\n",
    ///      "examples": [
    ///        "NL"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_country_name": {
    ///      "description": "Country name of a Customer (applicable when
    /// `is_private` is `false`, defaults to `NL`)",
    ///      "examples": [
    ///        "Nederland"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_extra_information": {
    ///      "description": "Extra line of Customer address information",
    ///      "examples": [
    ///        "2nd floor"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_postal_code": {
    ///      "description": "Postal code of the address of a Customer (required
    /// when `is_private` is `false`)",
    ///      "examples": [
    ///        "1012 AB"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_street": {
    ///      "description": "Street and house number of the address of a
    /// Customer (required when `is_private` is `false`)",
    ///      "examples": [
    ///        "Rozengracht 75a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "archived": {
    ///      "description": "Whether or not the item has been archived.",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "attn": {
    ///      "description": "To the attention of",
    ///      "examples": [
    ///        "Finance Department"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "cc_emails": {
    ///      "description": "An array of e-mail addresses to CC when the Invoice
    /// is sent",
    ///      "examples": [
    ///        [
    ///          "example@email.com",
    ///          "example2@email.com"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "citizen_service_number": {
    ///      "description": "Citizen service number (BSN-nummer) of a Customer
    /// (applicable when `is_private` is `true`)",
    ///      "examples": [
    ///        "123456789"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "coc_number": {
    ///      "description": "The Chamber of Commerce number (KvK-nummer) of a
    /// Customer (applicable when `is_private` is `false`)",
    ///      "examples": [
    ///        "41202536"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_name": {
    ///      "description": "Either a company name (when `is_private` is `false`) or a private person's full name (when `is_private` is `true`)",
    ///      "examples": [
    ///        "Jortt"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "date_of_birth": {
    ///      "description": "Date of birth of a Customer (applicable when
    /// `is_private` is `true`)",
    ///      "examples": [
    ///        "1985-04-29"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "default_discount_description": {
    ///      "description": "Description a default discount to apply to any
    /// invoices or estimates created for this customer",
    ///      "examples": [
    ///        "this is a description example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "default_discount_percentage": {
    ///      "description": "The default discount to apply expressed as a
    /// percentage",
    ///      "examples": [
    ///        21
    ///      ],
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "default_label_id": {
    ///      "description": "Resource identifier (UUID) of the label to be set
    /// as default for a customer, which will automatically be\napplied to their
    /// invoices & estimates.\n",
    ///      "examples": [
    ///        "57aab2d0-16b8-013d-3d2c-42742b204134"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "default_ledger_account_id": {
    ///      "description": "Resource identifier (UUID) of the ledger account to
    /// be set as default for a customer, which will\nautomatically be applied
    /// to their invoices.\n",
    ///      "examples": [
    ///        "61a5b600-16bc-013d-3d2d-42742b204134"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "email": {
    ///      "description": "E-mail address to send the Invoice to",
    ///      "examples": [
    ///        "example@email.com"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "email_salutation": {
    ///      "description": "Salutation used in the e-mail (template) when
    /// sending an Invoice",
    ///      "examples": [
    ///        "Geachte mevrouw,"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "first_name": {
    ///      "description": "First name of a Customer (applicable when
    /// `is_private` is `true`)",
    ///      "examples": [
    ///        "Jane"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "initials": {
    ///      "description": "Initials of a Customer (applicable when
    /// `is_private` is `true`)",
    ///      "examples": [
    ///        "FL"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "invoice_language": {
    ///      "description": "The language in which the Invoice will be
    /// translated",
    ///      "examples": [
    ///        "nl"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "nl",
    ///        "de",
    ///        "en",
    ///        "fr",
    ///        "es"
    ///      ]
    ///    },
    ///    "is_private": {
    ///      "description": "Whether this Customer is a private person (`true`)
    /// or a company (`false`)",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "last_name": {
    ///      "description": "Last name of a Customer (applicable when
    /// `is_private` is `true`)",
    ///      "examples": [
    ///        "Doe"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "mollie_customer_id": {
    ///      "description": "Unique ID of the customer in Mollie",
    ///      "examples": [
    ///        "cst_kEn1PlbGa"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "mollie_direct_debit_status": {
    ///      "description": "The status of a mollie direct debit request.
    /// Options are:\n  - `mollie_direct_debit_requested` when we successfully
    /// received your request to ask for a\n  direct debit authorization for
    /// this customer.\n  - `mollie_first_payment_sent` when we have sent the
    /// first email to the customer with a request for an\n  authorization
    /// payment.\n  - `mollie_direct_debit_accepted` when the customer has paid
    /// the authorization payment. In this case\n  the customer will have a
    /// `mollie_mandate_id` and `mollie_customer_id`.\n  -
    /// `mollie_direct_debit_invalid` when the direct debit authorization is
    /// invalid.\n",
    ///      "examples": [
    ///        "mollie_direct_debit_requested"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "mollie_direct_debit_requested",
    ///        "mollie_first_payment_sent",
    ///        "mollie_direct_debit_accepted",
    ///        "mollie_direct_debit_invalid"
    ///      ]
    ///    },
    ///    "mollie_mandate_id": {
    ///      "description": "Unique ID of the mandate of a customer in Mollie",
    ///      "examples": [
    ///        "mdt_h3gAaD5zP"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "payment_method_invoice": {
    ///      "description": "How the Invoice can be paid. Determines the payment instructions printed on the Invoice. Choose from:\n  - `already_paid` when the Invoice has already been paid. No payment instructions will be printed on the Invoice.\n  - `pay_later` will print payment instructions on the Invoice.\n  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com). Only for Jortt Plus users.\n\nThe default is `pay_later`.\n",
    ///      "examples": [
    ///        "pay_later"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "pay_later",
    ///        "direct_debit",
    ///        "already_paid"
    ///      ]
    ///    },
    ///    "payment_term": {
    ///      "description": "Payment term for Invoices (in days, defaults to
    /// 30)",
    ///      "examples": [
    ///        30
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "peppol_identifier": {
    ///      "description": "Code used to identify a Peppol legal entity. Used
    /// when sending invoices via Peppol",
    ///      "examples": [
    ///        12345677
    ///      ],
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "peppol_scheme_code": {
    ///      "description": "Prefix describing the scheme of the peppol
    /// identifier. Used when sending invoices via Peppol",
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "phonenumber": {
    ///      "description": "A Customer's phone number",
    ///      "examples": [
    ///        "+31658798654"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "reference": {
    ///      "description": "Custom reference (for example the ID of a customer
    /// in an external CRM)",
    ///      "examples": [
    ///        "BX123-123"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "shift_vat": {
    ///      "description": "Whether or not to shift the VAT for a Customer
    /// (applicable when `is_private` is `false`)",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "vat_number": {
    ///      "description": "The VAT number (BTW-nummer) of a Customer (applicable when `is_private` is `false` and `shift_vat` is\n`true`)\n",
    ///      "examples": [
    ///        "NL000099998B57"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "website": {
    ///      "description": "A Customer's website",
    ///      "examples": [
    ///        "www.example.com"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesCustomer {
        ///Extra Customer information
        pub additional_information: ::std::string::String,
        ///City of the address of a Customer (required when `is_private` is
        /// `false`)
        pub address_city: ::std::string::String,
        ///Country code of a Customer in [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2)
        ///format (required when `is_private` is `false`, defaults to `NL`)
        pub address_country_code: ::std::string::String,
        ///Country name of a Customer (applicable when `is_private` is `false`,
        /// defaults to `NL`)
        pub address_country_name: ::std::string::String,
        ///Extra line of Customer address information
        pub address_extra_information: ::std::string::String,
        ///Postal code of the address of a Customer (required when `is_private`
        /// is `false`)
        pub address_postal_code: ::std::string::String,
        ///Street and house number of the address of a Customer (required when
        /// `is_private` is `false`)
        pub address_street: ::std::string::String,
        ///Whether or not the item has been archived.
        pub archived: bool,
        ///To the attention of
        pub attn: ::std::string::String,
        ///An array of e-mail addresses to CC when the Invoice is sent
        pub cc_emails: ::std::vec::Vec<::std::string::String>,
        ///Citizen service number (BSN-nummer) of a Customer (applicable when
        /// `is_private` is `true`)
        pub citizen_service_number: ::std::string::String,
        ///The Chamber of Commerce number (KvK-nummer) of a Customer
        /// (applicable when `is_private` is `false`)
        pub coc_number: ::std::string::String,
        ///Either a company name (when `is_private` is `false`) or a private
        /// person's full name (when `is_private` is `true`)
        pub customer_name: ::std::string::String,
        ///Date of birth of a Customer (applicable when `is_private` is `true`)
        pub date_of_birth: ::chrono::naive::NaiveDate,
        ///Description a default discount to apply to any invoices or estimates
        /// created for this customer
        pub default_discount_description: ::std::string::String,
        ///The default discount to apply expressed as a percentage
        pub default_discount_percentage: i64,
        ///Resource identifier (UUID) of the label to be set as default for a
        /// customer, which will automatically be applied to their
        /// invoices & estimates.
        pub default_label_id: ::std::string::String,
        ///Resource identifier (UUID) of the ledger account to be set as
        /// default for a customer, which will automatically be applied
        /// to their invoices.
        pub default_ledger_account_id: ::std::string::String,
        ///E-mail address to send the Invoice to
        pub email: ::std::string::String,
        ///Salutation used in the e-mail (template) when sending an Invoice
        pub email_salutation: ::std::string::String,
        ///First name of a Customer (applicable when `is_private` is `true`)
        pub first_name: ::std::string::String,
        ///Resource identifier (UUID)
        pub id: ::std::string::String,
        ///Initials of a Customer (applicable when `is_private` is `true`)
        pub initials: ::std::string::String,
        ///The language in which the Invoice will be translated
        pub invoice_language: JorttV1EntitiesCustomerInvoiceLanguage,
        ///Whether this Customer is a private person (`true`) or a company
        /// (`false`)
        pub is_private: bool,
        ///Last name of a Customer (applicable when `is_private` is `true`)
        pub last_name: ::std::string::String,
        ///Unique ID of the customer in Mollie
        pub mollie_customer_id: ::std::string::String,
        ///The status of a mollie direct debit request. Options are:
        ///  - `mollie_direct_debit_requested` when we successfully received
        ///    your request to ask for a
        ///  direct debit authorization for this customer.
        ///  - `mollie_first_payment_sent` when we have sent the first email to
        ///    the customer with a request for an
        ///  authorization payment.
        ///  - `mollie_direct_debit_accepted` when the customer has paid the
        ///    authorization payment. In this case
        ///  the customer will have a `mollie_mandate_id` and
        /// `mollie_customer_id`.
        ///  - `mollie_direct_debit_invalid` when the direct debit authorization
        ///    is invalid.
        pub mollie_direct_debit_status: JorttV1EntitiesCustomerMollieDirectDebitStatus,
        ///Unique ID of the mandate of a customer in Mollie
        pub mollie_mandate_id: ::std::string::String,
        ///How the Invoice can be paid. Determines the payment instructions
        /// printed on the Invoice. Choose from:
        ///  - `already_paid` when the Invoice has already been paid. No payment
        ///    instructions will be printed on the Invoice.
        ///  - `pay_later` will print payment instructions on the Invoice.
        ///  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com).
        ///    Only for Jortt Plus users.
        ///
        ///The default is `pay_later`.
        pub payment_method_invoice: JorttV1EntitiesCustomerPaymentMethodInvoice,
        ///Payment term for Invoices (in days, defaults to 30)
        pub payment_term: i32,
        ///Code used to identify a Peppol legal entity. Used when sending
        /// invoices via Peppol
        pub peppol_identifier: i64,
        ///Prefix describing the scheme of the peppol identifier. Used when
        /// sending invoices via Peppol
        pub peppol_scheme_code: i64,
        ///A Customer's phone number
        pub phonenumber: ::std::string::String,
        ///Custom reference (for example the ID of a customer in an external
        /// CRM)
        pub reference: ::std::string::String,
        ///Whether or not to shift the VAT for a Customer (applicable when
        /// `is_private` is `false`)
        pub shift_vat: bool,
        ///The VAT number (BTW-nummer) of a Customer (applicable when
        /// `is_private` is `false` and `shift_vat` is `true`)
        pub vat_number: ::std::string::String,
        ///A Customer's website
        pub website: ::std::string::String,
    }

    impl ::std::convert::From<&JorttV1EntitiesCustomer> for JorttV1EntitiesCustomer {
        fn from(value: &JorttV1EntitiesCustomer) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesCustomerDetails`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "id",
    ///    "total_due",
    ///    "total_late",
    ///    "total_revenue"
    ///  ],
    ///  "properties": {
    ///    "id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "total_due": {
    ///      "description": "Hash of the amount and invoice count of the total
    /// due for the customer\n",
    ///      "examples": [
    ///        {
    ///          "amount": 123.21,
    ///          "count": 2
    ///        }
    ///      ],
    ///      "type": "object"
    ///    },
    ///    "total_late": {
    ///      "description": "Hash of the amount and invoice count of the total
    /// late for the customer\n",
    ///      "examples": [
    ///        {
    ///          "amount": 123.21,
    ///          "count": 2
    ///        }
    ///      ],
    ///      "type": "object"
    ///    },
    ///    "total_revenue": {
    ///      "description": "Hash of the amount and invoice count of the total
    /// revenue for the customer\n",
    ///      "examples": [
    ///        {
    ///          "amount": 123.21,
    ///          "count": 2
    ///        }
    ///      ],
    ///      "type": "object"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesCustomerDetails {
        ///Resource identifier (UUID)
        pub id: ::std::string::String,
        ///Hash of the amount and invoice count of the total due for the
        /// customer
        pub total_due: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        ///Hash of the amount and invoice count of the total late for the
        /// customer
        pub total_late: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        ///Hash of the amount and invoice count of the total revenue for the
        /// customer
        pub total_revenue: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    }

    impl ::std::convert::From<&JorttV1EntitiesCustomerDetails> for JorttV1EntitiesCustomerDetails {
        fn from(value: &JorttV1EntitiesCustomerDetails) -> Self {
            value.clone()
        }
    }

    ///The language in which the Invoice will be translated
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The language in which the Invoice will be translated",
    ///  "examples": [
    ///    "nl"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "nl",
    ///    "de",
    ///    "en",
    ///    "fr",
    ///    "es"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum JorttV1EntitiesCustomerInvoiceLanguage {
        #[serde(rename = "nl")]
        Nl,
        #[serde(rename = "de")]
        De,
        #[serde(rename = "en")]
        En,
        #[serde(rename = "fr")]
        Fr,
        #[serde(rename = "es")]
        Es,
    }

    impl ::std::convert::From<&Self> for JorttV1EntitiesCustomerInvoiceLanguage {
        fn from(value: &JorttV1EntitiesCustomerInvoiceLanguage) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for JorttV1EntitiesCustomerInvoiceLanguage {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Nl => f.write_str("nl"),
                Self::De => f.write_str("de"),
                Self::En => f.write_str("en"),
                Self::Fr => f.write_str("fr"),
                Self::Es => f.write_str("es"),
            }
        }
    }

    impl ::std::str::FromStr for JorttV1EntitiesCustomerInvoiceLanguage {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "nl" => Ok(Self::Nl),
                "de" => Ok(Self::De),
                "en" => Ok(Self::En),
                "fr" => Ok(Self::Fr),
                "es" => Ok(Self::Es),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for JorttV1EntitiesCustomerInvoiceLanguage {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for JorttV1EntitiesCustomerInvoiceLanguage {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for JorttV1EntitiesCustomerInvoiceLanguage {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///The status of a mollie direct debit request. Options are:
    ///  - `mollie_direct_debit_requested` when we successfully received your
    ///    request to ask for a
    ///  direct debit authorization for this customer.
    ///  - `mollie_first_payment_sent` when we have sent the first email to the
    ///    customer with a request for an
    ///  authorization payment.
    ///  - `mollie_direct_debit_accepted` when the customer has paid the
    ///    authorization payment. In this case
    ///  the customer will have a `mollie_mandate_id` and `mollie_customer_id`.
    ///  - `mollie_direct_debit_invalid` when the direct debit authorization is
    ///    invalid.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The status of a mollie direct debit request. Options
    /// are:\n  - `mollie_direct_debit_requested` when we successfully received
    /// your request to ask for a\n  direct debit authorization for this
    /// customer.\n  - `mollie_first_payment_sent` when we have sent the first
    /// email to the customer with a request for an\n  authorization payment.\n
    /// - `mollie_direct_debit_accepted` when the customer has paid the
    /// authorization payment. In this case\n  the customer will have a
    /// `mollie_mandate_id` and `mollie_customer_id`.\n  -
    /// `mollie_direct_debit_invalid` when the direct debit authorization is
    /// invalid.\n",
    ///  "examples": [
    ///    "mollie_direct_debit_requested"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "mollie_direct_debit_requested",
    ///    "mollie_first_payment_sent",
    ///    "mollie_direct_debit_accepted",
    ///    "mollie_direct_debit_invalid"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum JorttV1EntitiesCustomerMollieDirectDebitStatus {
        #[serde(rename = "mollie_direct_debit_requested")]
        MollieDirectDebitRequested,
        #[serde(rename = "mollie_first_payment_sent")]
        MollieFirstPaymentSent,
        #[serde(rename = "mollie_direct_debit_accepted")]
        MollieDirectDebitAccepted,
        #[serde(rename = "mollie_direct_debit_invalid")]
        MollieDirectDebitInvalid,
    }

    impl ::std::convert::From<&Self> for JorttV1EntitiesCustomerMollieDirectDebitStatus {
        fn from(value: &JorttV1EntitiesCustomerMollieDirectDebitStatus) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for JorttV1EntitiesCustomerMollieDirectDebitStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::MollieDirectDebitRequested => f.write_str("mollie_direct_debit_requested"),
                Self::MollieFirstPaymentSent => f.write_str("mollie_first_payment_sent"),
                Self::MollieDirectDebitAccepted => f.write_str("mollie_direct_debit_accepted"),
                Self::MollieDirectDebitInvalid => f.write_str("mollie_direct_debit_invalid"),
            }
        }
    }

    impl ::std::str::FromStr for JorttV1EntitiesCustomerMollieDirectDebitStatus {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "mollie_direct_debit_requested" => Ok(Self::MollieDirectDebitRequested),
                "mollie_first_payment_sent" => Ok(Self::MollieFirstPaymentSent),
                "mollie_direct_debit_accepted" => Ok(Self::MollieDirectDebitAccepted),
                "mollie_direct_debit_invalid" => Ok(Self::MollieDirectDebitInvalid),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for JorttV1EntitiesCustomerMollieDirectDebitStatus {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String>
        for JorttV1EntitiesCustomerMollieDirectDebitStatus
    {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String>
        for JorttV1EntitiesCustomerMollieDirectDebitStatus
    {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///How the Invoice can be paid. Determines the payment instructions printed
    /// on the Invoice. Choose from:
    ///  - `already_paid` when the Invoice has already been paid. No payment
    ///    instructions will be printed on the Invoice.
    ///  - `pay_later` will print payment instructions on the Invoice.
    ///  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com).
    ///    Only for Jortt Plus users.
    ///
    ///The default is `pay_later`.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "How the Invoice can be paid. Determines the payment instructions printed on the Invoice. Choose from:\n  - `already_paid` when the Invoice has already been paid. No payment instructions will be printed on the Invoice.\n  - `pay_later` will print payment instructions on the Invoice.\n  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com). Only for Jortt Plus users.\n\nThe default is `pay_later`.\n",
    ///  "examples": [
    ///    "pay_later"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "pay_later",
    ///    "direct_debit",
    ///    "already_paid"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum JorttV1EntitiesCustomerPaymentMethodInvoice {
        #[serde(rename = "pay_later")]
        PayLater,
        #[serde(rename = "direct_debit")]
        DirectDebit,
        #[serde(rename = "already_paid")]
        AlreadyPaid,
    }

    impl ::std::convert::From<&Self> for JorttV1EntitiesCustomerPaymentMethodInvoice {
        fn from(value: &JorttV1EntitiesCustomerPaymentMethodInvoice) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for JorttV1EntitiesCustomerPaymentMethodInvoice {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::PayLater => f.write_str("pay_later"),
                Self::DirectDebit => f.write_str("direct_debit"),
                Self::AlreadyPaid => f.write_str("already_paid"),
            }
        }
    }

    impl ::std::str::FromStr for JorttV1EntitiesCustomerPaymentMethodInvoice {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "pay_later" => Ok(Self::PayLater),
                "direct_debit" => Ok(Self::DirectDebit),
                "already_paid" => Ok(Self::AlreadyPaid),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for JorttV1EntitiesCustomerPaymentMethodInvoice {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String>
        for JorttV1EntitiesCustomerPaymentMethodInvoice
    {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String>
        for JorttV1EntitiesCustomerPaymentMethodInvoice
    {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///`JorttV1EntitiesDiscount`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "description",
    ///    "percentage"
    ///  ],
    ///  "properties": {
    ///    "description": {
    ///      "description": "Description of the discount",
    ///      "examples": [
    ///        "this is a description example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "percentage": {
    ///      "description": "The discount to apply expressed as a percentage",
    ///      "examples": [
    ///        21
    ///      ],
    ///      "type": "integer",
    ///      "format": "int64"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesDiscount {
        ///Description of the discount
        pub description: ::std::string::String,
        ///The discount to apply expressed as a percentage
        pub percentage: i64,
    }

    impl ::std::convert::From<&JorttV1EntitiesDiscount> for JorttV1EntitiesDiscount {
        fn from(value: &JorttV1EntitiesDiscount) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesEntityDetailLink`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "extra_details"
    ///  ],
    ///  "properties": {
    ///    "extra_details": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Url"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesEntityDetailLink {
        pub extra_details: JorttV1EntitiesUrl,
    }

    impl ::std::convert::From<&JorttV1EntitiesEntityDetailLink> for JorttV1EntitiesEntityDetailLink {
        fn from(value: &JorttV1EntitiesEntityDetailLink) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesFile`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "id",
    ///    "mime_type",
    ///    "name"
    ///  ],
    ///  "properties": {
    ///    "id": {
    ///      "description": "The id of the attachment",
    ///      "examples": [
    ///        "531b4c45-1e15-420a-a5ff-bac58cf00b68"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "mime_type": {
    ///      "description": "The MIME type of the attachment",
    ///      "examples": [
    ///        "image/jpeg"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "image/bmp",
    ///        "image/x-windows-bmp",
    ///        "image/gif",
    ///        "image/jpeg",
    ///        "image/jpg",
    ///        "image/pjpeg",
    ///        "image/png",
    ///        "image/x-png",
    ///        "application/pdf",
    ///        "image/tif",
    ///        "image/x-tif",
    ///        "image/tiff",
    ///        "image/x-tiff",
    ///        "application/tif",
    ///        "application/x-tif",
    ///        "application/tiff",
    ///        "application/x-tiff",
    ///        "application/msword",
    ///        "application/vnd.openxmlformats-officedocument.wordprocessingml.
    /// document",
    ///        "application/vnd.ms-excel",
    ///        "application/vnd.openxmlformats-officedocument.spreadsheetml.
    /// sheet"
    ///      ]
    ///    },
    ///    "name": {
    ///      "description": "The name of the attachment",
    ///      "examples": [
    ///        "image.jpeg"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesFile {
        ///The id of the attachment
        pub id: ::std::string::String,
        ///The MIME type of the attachment
        pub mime_type: JorttV1EntitiesFileMimeType,
        ///The name of the attachment
        pub name: ::std::string::String,
    }

    impl ::std::convert::From<&JorttV1EntitiesFile> for JorttV1EntitiesFile {
        fn from(value: &JorttV1EntitiesFile) -> Self {
            value.clone()
        }
    }

    ///The MIME type of the attachment
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The MIME type of the attachment",
    ///  "examples": [
    ///    "image/jpeg"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "image/bmp",
    ///    "image/x-windows-bmp",
    ///    "image/gif",
    ///    "image/jpeg",
    ///    "image/jpg",
    ///    "image/pjpeg",
    ///    "image/png",
    ///    "image/x-png",
    ///    "application/pdf",
    ///    "image/tif",
    ///    "image/x-tif",
    ///    "image/tiff",
    ///    "image/x-tiff",
    ///    "application/tif",
    ///    "application/x-tif",
    ///    "application/tiff",
    ///    "application/x-tiff",
    ///    "application/msword",
    ///    "application/vnd.openxmlformats-officedocument.wordprocessingml.
    /// document",
    ///    "application/vnd.ms-excel",
    ///    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum JorttV1EntitiesFileMimeType {
        #[serde(rename = "image/bmp")]
        ImageBmp,
        #[serde(rename = "image/x-windows-bmp")]
        ImageXWindowsBmp,
        #[serde(rename = "image/gif")]
        ImageGif,
        #[serde(rename = "image/jpeg")]
        ImageJpeg,
        #[serde(rename = "image/jpg")]
        ImageJpg,
        #[serde(rename = "image/pjpeg")]
        ImagePjpeg,
        #[serde(rename = "image/png")]
        ImagePng,
        #[serde(rename = "image/x-png")]
        ImageXPng,
        #[serde(rename = "application/pdf")]
        ApplicationPdf,
        #[serde(rename = "image/tif")]
        ImageTif,
        #[serde(rename = "image/x-tif")]
        ImageXTif,
        #[serde(rename = "image/tiff")]
        ImageTiff,
        #[serde(rename = "image/x-tiff")]
        ImageXTiff,
        #[serde(rename = "application/tif")]
        ApplicationTif,
        #[serde(rename = "application/x-tif")]
        ApplicationXTif,
        #[serde(rename = "application/tiff")]
        ApplicationTiff,
        #[serde(rename = "application/x-tiff")]
        ApplicationXTiff,
        #[serde(rename = "application/msword")]
        ApplicationMsword,
        #[serde(
            rename = "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        )]
        ApplicationVndOpenxmlformatsOfficedocumentWordprocessingmlDocument,
        #[serde(rename = "application/vnd.ms-excel")]
        ApplicationVndMsExcel,
        #[serde(rename = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")]
        ApplicationVndOpenxmlformatsOfficedocumentSpreadsheetmlSheet,
    }

    impl ::std::convert::From<&Self> for JorttV1EntitiesFileMimeType {
        fn from(value: &JorttV1EntitiesFileMimeType) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for JorttV1EntitiesFileMimeType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::ImageBmp => f.write_str("image/bmp"),
                Self::ImageXWindowsBmp => f.write_str("image/x-windows-bmp"),
                Self::ImageGif => f.write_str("image/gif"),
                Self::ImageJpeg => f.write_str("image/jpeg"),
                Self::ImageJpg => f.write_str("image/jpg"),
                Self::ImagePjpeg => f.write_str("image/pjpeg"),
                Self::ImagePng => f.write_str("image/png"),
                Self::ImageXPng => f.write_str("image/x-png"),
                Self::ApplicationPdf => f.write_str("application/pdf"),
                Self::ImageTif => f.write_str("image/tif"),
                Self::ImageXTif => f.write_str("image/x-tif"),
                Self::ImageTiff => f.write_str("image/tiff"),
                Self::ImageXTiff => f.write_str("image/x-tiff"),
                Self::ApplicationTif => f.write_str("application/tif"),
                Self::ApplicationXTif => f.write_str("application/x-tif"),
                Self::ApplicationTiff => f.write_str("application/tiff"),
                Self::ApplicationXTiff => f.write_str("application/x-tiff"),
                Self::ApplicationMsword => f.write_str("application/msword"),
                Self::ApplicationVndOpenxmlformatsOfficedocumentWordprocessingmlDocument => f
                    .write_str(
                        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
                    ),
                Self::ApplicationVndMsExcel => f.write_str("application/vnd.ms-excel"),
                Self::ApplicationVndOpenxmlformatsOfficedocumentSpreadsheetmlSheet => {
                    f.write_str("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")
                }
            }
        }
    }

    impl ::std::str::FromStr for JorttV1EntitiesFileMimeType {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "image/bmp" => Ok(Self::ImageBmp),
                "image/x-windows-bmp" => Ok(Self::ImageXWindowsBmp),
                "image/gif" => Ok(Self::ImageGif),
                "image/jpeg" => Ok(Self::ImageJpeg),
                "image/jpg" => Ok(Self::ImageJpg),
                "image/pjpeg" => Ok(Self::ImagePjpeg),
                "image/png" => Ok(Self::ImagePng),
                "image/x-png" => Ok(Self::ImageXPng),
                "application/pdf" => Ok(Self::ApplicationPdf),
                "image/tif" => Ok(Self::ImageTif),
                "image/x-tif" => Ok(Self::ImageXTif),
                "image/tiff" => Ok(Self::ImageTiff),
                "image/x-tiff" => Ok(Self::ImageXTiff),
                "application/tif" => Ok(Self::ApplicationTif),
                "application/x-tif" => Ok(Self::ApplicationXTif),
                "application/tiff" => Ok(Self::ApplicationTiff),
                "application/x-tiff" => Ok(Self::ApplicationXTiff),
                "application/msword" => Ok(Self::ApplicationMsword),
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => {
                    Ok(Self::ApplicationVndOpenxmlformatsOfficedocumentWordprocessingmlDocument)
                }
                "application/vnd.ms-excel" => Ok(Self::ApplicationVndMsExcel),
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => {
                    Ok(Self::ApplicationVndOpenxmlformatsOfficedocumentSpreadsheetmlSheet)
                }
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for JorttV1EntitiesFileMimeType {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for JorttV1EntitiesFileMimeType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for JorttV1EntitiesFileMimeType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///`JorttV1EntitiesInvoice`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "created_at",
    ///    "credit_invoice_ids",
    ///    "credited_invoice_id",
    ///    "customer_address_city",
    ///    "customer_address_country_code",
    ///    "customer_address_country_name",
    ///    "customer_address_extra_information",
    ///    "customer_address_postal_code",
    ///    "customer_address_street",
    ///    "customer_attn",
    ///    "customer_company_name",
    ///    "customer_id",
    ///    "customer_in_eu",
    ///    "customer_is_private",
    ///    "customer_mail_cc_addresses",
    ///    "customer_mail_to",
    ///    "customer_reference",
    ///    "customer_vat_number",
    ///    "customer_vat_shifted",
    ///    "discounts",
    ///    "id",
    ///    "introduction",
    ///    "invoice_date",
    ///    "invoice_date_sent",
    ///    "invoice_delivery_period",
    ///    "invoice_delivery_period_end",
    ///    "invoice_due_amount",
    ///    "invoice_due_date",
    ///    "invoice_marked_free_of_vat",
    ///    "invoice_number",
    ///    "invoice_status",
    ///    "invoice_total",
    ///    "invoice_total_incl_vat",
    ///    "language",
    ///    "last_reminded_at",
    ///    "line_items",
    ///    "net_amounts",
    ///    "number_of_reminders_sent",
    ///    "payment_method",
    ///    "peppol_status",
    ///    "reference",
    ///    "remarks",
    ///    "send_method",
    ///    "tradename_id"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "description": "When the Invoice was created",
    ///      "examples": [
    ///        "2020-02-23T00:00:00+01:00"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "credit_invoice_ids": {
    ///      "description": "The ids of the invoices this Invoice is credited
    /// by",
    ///      "examples": [
    ///        ""
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "credited_invoice_id": {
    ///      "description": "Resource identifier (UUID) of the credited
    /// Invoice",
    ///      "examples": [
    ///        "4c23005c-ccd3-4294-bde6-24c726aa8810"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_address_city": {
    ///      "description": "City of the address of a Customer (required when
    /// `is_private` is `false`)",
    ///      "examples": [
    ///        "Amsterdam"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_address_country_code": {
    ///      "description": "Country code of a Customer in [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2)\nformat (required when `is_private` is `false`, defaults to `NL`)\n",
    ///      "examples": [
    ///        "NL"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_address_country_name": {
    ///      "description": "Country name of a Customer (applicable when
    /// `is_private` is `false`, defaults to `NL`)",
    ///      "examples": [
    ///        "Nederland"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_address_extra_information": {
    ///      "description": "Extra line of Customer address information",
    ///      "examples": [
    ///        "2nd floor"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_address_postal_code": {
    ///      "description": "Postal code of the address of a Customer (required
    /// when `is_private` is `false`)",
    ///      "examples": [
    ///        "1012 AB"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_address_street": {
    ///      "description": "Street and house number of the address of a
    /// Customer (required when `is_private` is `false`)",
    ///      "examples": [
    ///        "Rozengracht 75a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_attn": {
    ///      "description": "To the attention of",
    ///      "examples": [
    ///        "Finance Department"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_company_name": {
    ///      "description": "Either a company name (when `is_private` is `false`) or a private person's full name (when `is_private` is `true`)",
    ///      "examples": [
    ///        "Jortt"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_in_eu": {
    ///      "description": "Whether or not the Customer is in the EU (at the
    /// time of sending the Invoice)",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "customer_is_private": {
    ///      "description": "Whether this Customer is a private person (`true`)
    /// or a company (`false`)",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "customer_mail_cc_addresses": {
    ///      "description": "An array of e-mail addresses to CC when the Invoice
    /// is sent",
    ///      "examples": [
    ///        [
    ///          "example@email.com",
    ///          "example2@email.com"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "customer_mail_to": {
    ///      "description": "E-mail address to send the Invoice to",
    ///      "examples": [
    ///        "example@email.com"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_reference": {
    ///      "description": "Custom reference (for example the ID of a customer
    /// in an external CRM)",
    ///      "examples": [
    ///        "BX123-123"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_vat_number": {
    ///      "description": "The VAT number (BTW-nummer) of a Customer (applicable when `is_private` is `false` and `shift_vat` is\n`true`)\n",
    ///      "examples": [
    ///        "NL000099998B57"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_vat_shifted": {
    ///      "description": "Whether or not to shift the VAT for a Customer
    /// (applicable when `is_private` is `false`)",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "discounts": {
    ///      "description": "discounts applied to the invoice",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Jortt_V1_Entities_Discount"
    ///      }
    ///    },
    ///    "id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "introduction": {
    ///      "description": "Comments printed on the Invoice (above the line
    /// items)",
    ///      "examples": [
    ///        "example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "invoice_date": {
    ///      "description": "Date of the Invoice (determines the VAT period)",
    ///      "examples": [
    ///        "2020-02-23"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "invoice_date_sent": {
    ///      "description": "When the Invoice was sent",
    ///      "examples": [
    ///        "2020-02-23"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "invoice_delivery_period": {
    ///      "description": "Determines the profit and loss period start date of
    /// this Invoice. If `delivery_period_end` is not present the period is one
    /// month. **Required** if `delivery_period_end` is present.\n",
    ///      "examples": [
    ///        "2020-02-01"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "invoice_delivery_period_end": {
    ///      "description": "Determines the profit and loss period end date of
    /// this Invoice",
    ///      "examples": [
    ///        "2020-02-01"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "invoice_due_amount": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "invoice_due_date": {
    ///      "description": "When the Invoice should be paid",
    ///      "examples": [
    ///        "2020-03-22"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "invoice_marked_free_of_vat": {
    ///      "description": "Whether or not an Invoice is marked as having no
    /// VAT",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "invoice_number": {
    ///      "description": "The generated unique Invoice number for this
    /// Invoice (only set when an Invoice is sent)\n",
    ///      "examples": [
    ///        "202001-002"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "invoice_status": {
    ///      "description": "The status of an Invoice",
    ///      "examples": [
    ///        "draft"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "draft",
    ///        "sent"
    ///      ]
    ///    },
    ///    "invoice_total": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "invoice_total_incl_vat": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "language": {
    ///      "description": "The language in which the Invoice will be
    /// translated",
    ///      "examples": [
    ///        "nl"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "nl",
    ///        "de",
    ///        "en",
    ///        "fr",
    ///        "es"
    ///      ]
    ///    },
    ///    "last_reminded_at": {
    ///      "description": "When the last reminder was sent to the Customer",
    ///      "examples": [
    ///        "2026-01-28"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "line_items": {
    ///      "description": "line items of the invoice",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Jortt_V1_Entities_LineItem"
    ///      }
    ///    },
    ///    "net_amounts": {
    ///      "description": "Whether or not VAT is included in the
    /// `amount_per_unit` in the line item (this is typically used
    /// when\ninvoicing a private person rather than a company)\n",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "number_of_reminders_sent": {
    ///      "description": "Number of reminders sent to the Customer",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "payment_method": {
    ///      "description": "How the Invoice can be paid. Determines the payment instructions printed on the Invoice. Choose from:\n  - `already_paid` when the Invoice has already been paid. No payment instructions will be printed on the Invoice.\n  - `pay_later` will print payment instructions on the Invoice.\n  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com). Only for Jortt Plus users.\n\nThe default is `pay_later`.\n",
    ///      "examples": [
    ///        "pay_later"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "pay_later",
    ///        "direct_debit",
    ///        "already_paid"
    ///      ]
    ///    },
    ///    "peppol_status": {
    ///      "description": "A string reflecting the Peppol status of the
    /// invoice. Null if not sent via Peppol.",
    ///      "type": "string"
    ///    },
    ///    "reference": {
    ///      "description": "Custom reference (for example an order ID)",
    ///      "examples": [
    ///        "123"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "remarks": {
    ///      "description": "Remarks printed on the Invoice (under the line
    /// items)",
    ///      "examples": [
    ///        "example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "send_method": {
    ///      "description": "How the Invoice should be sent",
    ///      "examples": [
    ///        "email"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "email",
    ///        "peppol",
    ///        "self"
    ///      ]
    ///    },
    ///    "tradename_id": {
    ///      "description": "The ID of the Tradename used for this Invoice. It
    /// should a resource identifier (UUID). If not set the default Organization
    /// will be used.\n",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesInvoice {
        ///When the Invoice was created
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        ///The ids of the invoices this Invoice is credited by
        pub credit_invoice_ids: ::std::string::String,
        ///Resource identifier (UUID) of the credited Invoice
        pub credited_invoice_id: ::std::string::String,
        ///City of the address of a Customer (required when `is_private` is
        /// `false`)
        pub customer_address_city: ::std::string::String,
        ///Country code of a Customer in [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2)
        ///format (required when `is_private` is `false`, defaults to `NL`)
        pub customer_address_country_code: ::std::string::String,
        ///Country name of a Customer (applicable when `is_private` is `false`,
        /// defaults to `NL`)
        pub customer_address_country_name: ::std::string::String,
        ///Extra line of Customer address information
        pub customer_address_extra_information: ::std::string::String,
        ///Postal code of the address of a Customer (required when `is_private`
        /// is `false`)
        pub customer_address_postal_code: ::std::string::String,
        ///Street and house number of the address of a Customer (required when
        /// `is_private` is `false`)
        pub customer_address_street: ::std::string::String,
        ///To the attention of
        pub customer_attn: ::std::string::String,
        ///Either a company name (when `is_private` is `false`) or a private
        /// person's full name (when `is_private` is `true`)
        pub customer_company_name: ::std::string::String,
        ///Resource identifier (UUID)
        pub customer_id: ::std::string::String,
        ///Whether or not the Customer is in the EU (at the time of sending the
        /// Invoice)
        pub customer_in_eu: bool,
        ///Whether this Customer is a private person (`true`) or a company
        /// (`false`)
        pub customer_is_private: bool,
        ///An array of e-mail addresses to CC when the Invoice is sent
        pub customer_mail_cc_addresses: ::std::vec::Vec<::std::string::String>,
        ///E-mail address to send the Invoice to
        pub customer_mail_to: ::std::string::String,
        ///Custom reference (for example the ID of a customer in an external
        /// CRM)
        pub customer_reference: ::std::string::String,
        ///The VAT number (BTW-nummer) of a Customer (applicable when
        /// `is_private` is `false` and `shift_vat` is `true`)
        pub customer_vat_number: ::std::string::String,
        ///Whether or not to shift the VAT for a Customer (applicable when
        /// `is_private` is `false`)
        pub customer_vat_shifted: bool,
        ///discounts applied to the invoice
        pub discounts: ::std::vec::Vec<JorttV1EntitiesDiscount>,
        ///Resource identifier (UUID)
        pub id: ::std::string::String,
        ///Comments printed on the Invoice (above the line items)
        pub introduction: ::std::string::String,
        ///Date of the Invoice (determines the VAT period)
        pub invoice_date: ::chrono::naive::NaiveDate,
        ///When the Invoice was sent
        pub invoice_date_sent: ::chrono::naive::NaiveDate,
        ///Determines the profit and loss period start date of this Invoice. If
        /// `delivery_period_end` is not present the period is one month.
        /// **Required** if `delivery_period_end` is present.
        pub invoice_delivery_period: ::chrono::naive::NaiveDate,
        ///Determines the profit and loss period end date of this Invoice
        pub invoice_delivery_period_end: ::chrono::naive::NaiveDate,
        pub invoice_due_amount: JorttV1EntitiesAmount,
        ///When the Invoice should be paid
        pub invoice_due_date: ::chrono::naive::NaiveDate,
        ///Whether or not an Invoice is marked as having no VAT
        pub invoice_marked_free_of_vat: bool,
        ///The generated unique Invoice number for this Invoice (only set when
        /// an Invoice is sent)
        pub invoice_number: ::std::string::String,
        ///The status of an Invoice
        pub invoice_status: JorttV1EntitiesInvoiceInvoiceStatus,
        pub invoice_total: JorttV1EntitiesAmount,
        pub invoice_total_incl_vat: JorttV1EntitiesAmount,
        ///The language in which the Invoice will be translated
        pub language: JorttV1EntitiesInvoiceLanguage,
        ///When the last reminder was sent to the Customer
        pub last_reminded_at: ::chrono::naive::NaiveDate,
        ///line items of the invoice
        pub line_items: ::std::vec::Vec<JorttV1EntitiesLineItem>,
        ///Whether or not VAT is included in the `amount_per_unit` in the line
        /// item (this is typically used when invoicing a private person
        /// rather than a company)
        pub net_amounts: bool,
        ///Number of reminders sent to the Customer
        pub number_of_reminders_sent: i32,
        ///How the Invoice can be paid. Determines the payment instructions
        /// printed on the Invoice. Choose from:
        ///  - `already_paid` when the Invoice has already been paid. No payment
        ///    instructions will be printed on the Invoice.
        ///  - `pay_later` will print payment instructions on the Invoice.
        ///  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com).
        ///    Only for Jortt Plus users.
        ///
        ///The default is `pay_later`.
        pub payment_method: JorttV1EntitiesInvoicePaymentMethod,
        ///A string reflecting the Peppol status of the invoice. Null if not
        /// sent via Peppol.
        pub peppol_status: ::std::string::String,
        ///Custom reference (for example an order ID)
        pub reference: ::std::string::String,
        ///Remarks printed on the Invoice (under the line items)
        pub remarks: ::std::string::String,
        ///How the Invoice should be sent
        pub send_method: JorttV1EntitiesInvoiceSendMethod,
        ///The ID of the Tradename used for this Invoice. It should a resource
        /// identifier (UUID). If not set the default Organization will be used.
        pub tradename_id: ::std::string::String,
    }

    impl ::std::convert::From<&JorttV1EntitiesInvoice> for JorttV1EntitiesInvoice {
        fn from(value: &JorttV1EntitiesInvoice) -> Self {
            value.clone()
        }
    }

    ///The status of an Invoice
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The status of an Invoice",
    ///  "examples": [
    ///    "draft"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "draft",
    ///    "sent"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum JorttV1EntitiesInvoiceInvoiceStatus {
        #[serde(rename = "draft")]
        Draft,
        #[serde(rename = "sent")]
        Sent,
    }

    impl ::std::convert::From<&Self> for JorttV1EntitiesInvoiceInvoiceStatus {
        fn from(value: &JorttV1EntitiesInvoiceInvoiceStatus) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for JorttV1EntitiesInvoiceInvoiceStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Draft => f.write_str("draft"),
                Self::Sent => f.write_str("sent"),
            }
        }
    }

    impl ::std::str::FromStr for JorttV1EntitiesInvoiceInvoiceStatus {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "draft" => Ok(Self::Draft),
                "sent" => Ok(Self::Sent),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for JorttV1EntitiesInvoiceInvoiceStatus {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for JorttV1EntitiesInvoiceInvoiceStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for JorttV1EntitiesInvoiceInvoiceStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///The language in which the Invoice will be translated
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The language in which the Invoice will be translated",
    ///  "examples": [
    ///    "nl"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "nl",
    ///    "de",
    ///    "en",
    ///    "fr",
    ///    "es"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum JorttV1EntitiesInvoiceLanguage {
        #[serde(rename = "nl")]
        Nl,
        #[serde(rename = "de")]
        De,
        #[serde(rename = "en")]
        En,
        #[serde(rename = "fr")]
        Fr,
        #[serde(rename = "es")]
        Es,
    }

    impl ::std::convert::From<&Self> for JorttV1EntitiesInvoiceLanguage {
        fn from(value: &JorttV1EntitiesInvoiceLanguage) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for JorttV1EntitiesInvoiceLanguage {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Nl => f.write_str("nl"),
                Self::De => f.write_str("de"),
                Self::En => f.write_str("en"),
                Self::Fr => f.write_str("fr"),
                Self::Es => f.write_str("es"),
            }
        }
    }

    impl ::std::str::FromStr for JorttV1EntitiesInvoiceLanguage {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "nl" => Ok(Self::Nl),
                "de" => Ok(Self::De),
                "en" => Ok(Self::En),
                "fr" => Ok(Self::Fr),
                "es" => Ok(Self::Es),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for JorttV1EntitiesInvoiceLanguage {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for JorttV1EntitiesInvoiceLanguage {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for JorttV1EntitiesInvoiceLanguage {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///`JorttV1EntitiesInvoiceLineItemSuggestion`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "amount",
    ///    "description",
    ///    "ledger_account_id",
    ///    "quantity",
    ///    "vat"
    ///  ],
    ///  "properties": {
    ///    "amount": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "description": {
    ///      "description": "Description of the line item",
    ///      "examples": [
    ///        "this is a description example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "ledger_account_id": {
    ///      "description": "Resource identifier (UUID) of the Ledger Account
    /// for this line_item",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "quantity": {
    ///      "description": "(**deprecated** in favour of `number_of_units`)
    /// Number of units of the line item",
    ///      "examples": [
    ///        3.14
    ///      ],
    ///      "type": "number",
    ///      "format": "double"
    ///    },
    ///    "vat": {
    ///      "description": "(**deprecated** in favour of `vat_percentage`) VAT
    /// percentage of the line item",
    ///      "examples": [
    ///        21
    ///      ],
    ///      "type": "integer",
    ///      "format": "int64"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesInvoiceLineItemSuggestion {
        pub amount: JorttV1EntitiesAmount,
        ///Description of the line item
        pub description: ::std::string::String,
        ///Resource identifier (UUID) of the Ledger Account for this line_item
        pub ledger_account_id: ::std::string::String,
        pub quantity: f64,
        ///(**deprecated** in favour of `vat_percentage`) VAT percentage of the
        /// line item
        pub vat: i64,
    }

    impl ::std::convert::From<&JorttV1EntitiesInvoiceLineItemSuggestion>
        for JorttV1EntitiesInvoiceLineItemSuggestion
    {
        fn from(value: &JorttV1EntitiesInvoiceLineItemSuggestion) -> Self {
            value.clone()
        }
    }

    ///How the Invoice can be paid. Determines the payment instructions printed
    /// on the Invoice. Choose from:
    ///  - `already_paid` when the Invoice has already been paid. No payment
    ///    instructions will be printed on the Invoice.
    ///  - `pay_later` will print payment instructions on the Invoice.
    ///  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com).
    ///    Only for Jortt Plus users.
    ///
    ///The default is `pay_later`.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "How the Invoice can be paid. Determines the payment instructions printed on the Invoice. Choose from:\n  - `already_paid` when the Invoice has already been paid. No payment instructions will be printed on the Invoice.\n  - `pay_later` will print payment instructions on the Invoice.\n  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com). Only for Jortt Plus users.\n\nThe default is `pay_later`.\n",
    ///  "examples": [
    ///    "pay_later"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "pay_later",
    ///    "direct_debit",
    ///    "already_paid"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum JorttV1EntitiesInvoicePaymentMethod {
        #[serde(rename = "pay_later")]
        PayLater,
        #[serde(rename = "direct_debit")]
        DirectDebit,
        #[serde(rename = "already_paid")]
        AlreadyPaid,
    }

    impl ::std::convert::From<&Self> for JorttV1EntitiesInvoicePaymentMethod {
        fn from(value: &JorttV1EntitiesInvoicePaymentMethod) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for JorttV1EntitiesInvoicePaymentMethod {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::PayLater => f.write_str("pay_later"),
                Self::DirectDebit => f.write_str("direct_debit"),
                Self::AlreadyPaid => f.write_str("already_paid"),
            }
        }
    }

    impl ::std::str::FromStr for JorttV1EntitiesInvoicePaymentMethod {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "pay_later" => Ok(Self::PayLater),
                "direct_debit" => Ok(Self::DirectDebit),
                "already_paid" => Ok(Self::AlreadyPaid),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for JorttV1EntitiesInvoicePaymentMethod {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for JorttV1EntitiesInvoicePaymentMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for JorttV1EntitiesInvoicePaymentMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///How the Invoice should be sent
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "How the Invoice should be sent",
    ///  "examples": [
    ///    "email"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "email",
    ///    "peppol",
    ///    "self"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum JorttV1EntitiesInvoiceSendMethod {
        #[serde(rename = "email")]
        Email,
        #[serde(rename = "peppol")]
        Peppol,
        #[serde(rename = "self")]
        Self_,
    }

    impl ::std::convert::From<&Self> for JorttV1EntitiesInvoiceSendMethod {
        fn from(value: &JorttV1EntitiesInvoiceSendMethod) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for JorttV1EntitiesInvoiceSendMethod {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Email => f.write_str("email"),
                Self::Peppol => f.write_str("peppol"),
                Self::Self_ => f.write_str("self"),
            }
        }
    }

    impl ::std::str::FromStr for JorttV1EntitiesInvoiceSendMethod {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "email" => Ok(Self::Email),
                "peppol" => Ok(Self::Peppol),
                "self" => Ok(Self::Self_),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for JorttV1EntitiesInvoiceSendMethod {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for JorttV1EntitiesInvoiceSendMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for JorttV1EntitiesInvoiceSendMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///`JorttV1EntitiesInvoiceSummary`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "amount",
    ///    "count"
    ///  ],
    ///  "properties": {
    ///    "amount": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "count": {
    ///      "description": "The number of invoices in this group.",
    ///      "type": "integer",
    ///      "format": "int32"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesInvoiceSummary {
        pub amount: JorttV1EntitiesAmount,
        ///The number of invoices in this group.
        pub count: i32,
    }

    impl ::std::convert::From<&JorttV1EntitiesInvoiceSummary> for JorttV1EntitiesInvoiceSummary {
        fn from(value: &JorttV1EntitiesInvoiceSummary) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesInvoicesSummary`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "due_and_late",
    ///    "late",
    ///    "sent"
    ///  ],
    ///  "properties": {
    ///    "due_and_late": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_InvoiceSummary"
    ///    },
    ///    "late": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_InvoiceSummary"
    ///    },
    ///    "sent": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_InvoiceSummary"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesInvoicesSummary {
        pub due_and_late: JorttV1EntitiesInvoiceSummary,
        pub late: JorttV1EntitiesInvoiceSummary,
        pub sent: JorttV1EntitiesInvoiceSummary,
    }

    impl ::std::convert::From<&JorttV1EntitiesInvoicesSummary> for JorttV1EntitiesInvoicesSummary {
        fn from(value: &JorttV1EntitiesInvoicesSummary) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesLabel`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "category",
    ///    "description",
    ///    "id"
    ///  ],
    ///  "properties": {
    ///    "category": {
    ///      "description": "The category of a Label",
    ///      "examples": [
    ///        "user_label"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "user_label",
    ///        "tradename_label",
    ///        "project_label"
    ///      ]
    ///    },
    ///    "description": {
    ///      "description": "The description of a Label",
    ///      "examples": [
    ///        "My Label"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesLabel {
        ///The category of a Label
        pub category: JorttV1EntitiesLabelCategory,
        ///The description of a Label
        pub description: ::std::string::String,
        ///Resource identifier (UUID)
        pub id: ::std::string::String,
    }

    impl ::std::convert::From<&JorttV1EntitiesLabel> for JorttV1EntitiesLabel {
        fn from(value: &JorttV1EntitiesLabel) -> Self {
            value.clone()
        }
    }

    ///The category of a Label
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The category of a Label",
    ///  "examples": [
    ///    "user_label"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "user_label",
    ///    "tradename_label",
    ///    "project_label"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum JorttV1EntitiesLabelCategory {
        #[serde(rename = "user_label")]
        UserLabel,
        #[serde(rename = "tradename_label")]
        TradenameLabel,
        #[serde(rename = "project_label")]
        ProjectLabel,
    }

    impl ::std::convert::From<&Self> for JorttV1EntitiesLabelCategory {
        fn from(value: &JorttV1EntitiesLabelCategory) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for JorttV1EntitiesLabelCategory {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::UserLabel => f.write_str("user_label"),
                Self::TradenameLabel => f.write_str("tradename_label"),
                Self::ProjectLabel => f.write_str("project_label"),
            }
        }
    }

    impl ::std::str::FromStr for JorttV1EntitiesLabelCategory {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "user_label" => Ok(Self::UserLabel),
                "tradename_label" => Ok(Self::TradenameLabel),
                "project_label" => Ok(Self::ProjectLabel),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for JorttV1EntitiesLabelCategory {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for JorttV1EntitiesLabelCategory {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for JorttV1EntitiesLabelCategory {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///`JorttV1EntitiesLedgerAccount`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "ledger_account_id",
    ///    "name",
    ///    "parent_ledger_account_id",
    ///    "selectable"
    ///  ],
    ///  "properties": {
    ///    "ledger_account_id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "name": {
    ///      "description": "A human readable name describing the Ledger
    /// Account",
    ///      "examples": [
    ///        "Uitbesteed werk"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "parent_ledger_account_id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "selectable": {
    ///      "description": "Whether you can choose this Ledger Account in
    /// Bookings and/or Invoices.\nSince the Ledger is a tree of Ledger Accounts
    /// some Ledger Accounts serve as Nodes, to group underlying Ledger
    /// Accounts.\nThese Ledger Accounts can not be used in Invoices or
    /// Bookings, typically the underlying Ledger Accounts (Leaves) can be
    /// used.\n",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesLedgerAccount {
        ///Resource identifier (UUID)
        pub ledger_account_id: ::std::string::String,
        ///A human readable name describing the Ledger Account
        pub name: ::std::string::String,
        ///Resource identifier (UUID)
        pub parent_ledger_account_id: ::std::string::String,
        ///Whether you can choose this Ledger Account in Bookings and/or
        /// Invoices. Since the Ledger is a tree of Ledger Accounts some
        /// Ledger Accounts serve as Nodes, to group underlying Ledger Accounts.
        /// These Ledger Accounts can not be used in Invoices or Bookings,
        /// typically the underlying Ledger Accounts (Leaves) can be used.
        pub selectable: bool,
    }

    impl ::std::convert::From<&JorttV1EntitiesLedgerAccount> for JorttV1EntitiesLedgerAccount {
        fn from(value: &JorttV1EntitiesLedgerAccount) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesLineItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "amount_per_unit",
    ///    "description",
    ///    "ledger_account_id",
    ///    "number_of_units",
    ///    "total_amount_excl_vat",
    ///    "units",
    ///    "vat",
    ///    "vat_percentage"
    ///  ],
    ///  "properties": {
    ///    "amount_per_unit": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "description": {
    ///      "description": "Description of the line item",
    ///      "examples": [
    ///        "this is a description example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "ledger_account_id": {
    ///      "description": "Resource identifier (UUID) of the Ledger Account
    /// for this line_item",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "number_of_units": {
    ///      "description": "Number of units of the line item as a string",
    ///      "examples": [
    ///        "3.14"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "total_amount_excl_vat": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "units": {
    ///      "description": "(**deprecated** in favour of `number_of_units`)
    /// Number of units of the line item",
    ///      "examples": [
    ///        3.14
    ///      ],
    ///      "type": "number",
    ///      "format": "double"
    ///    },
    ///    "vat": {
    ///      "description": "(**deprecated** in favour of `vat_percentage`) VAT
    /// percentage of the line item",
    ///      "examples": [
    ///        21
    ///      ],
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "vat_percentage": {
    ///      "description": "VAT percentage of the line item as a string",
    ///      "examples": [
    ///        "21.0"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesLineItem {
        pub amount_per_unit: JorttV1EntitiesAmount,
        ///Description of the line item
        pub description: ::std::string::String,
        ///Resource identifier (UUID) of the Ledger Account for this line_item
        pub ledger_account_id: ::std::string::String,
        ///Number of units of the line item as a string
        pub number_of_units: ::std::string::String,
        pub total_amount_excl_vat: JorttV1EntitiesAmount,
        pub units: f64,
        ///(**deprecated** in favour of `vat_percentage`) VAT percentage of the
        /// line item
        pub vat: i64,
        ///VAT percentage of the line item as a string
        pub vat_percentage: ::std::string::String,
    }

    impl ::std::convert::From<&JorttV1EntitiesLineItem> for JorttV1EntitiesLineItem {
        fn from(value: &JorttV1EntitiesLineItem) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesLink`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "documentation",
    ///    "next",
    ///    "previous",
    ///    "self"
    ///  ],
    ///  "properties": {
    ///    "documentation": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Url"
    ///    },
    ///    "next": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Url"
    ///    },
    ///    "previous": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Url"
    ///    },
    ///    "self": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Url"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesLink {
        pub documentation: JorttV1EntitiesUrl,
        pub next: JorttV1EntitiesUrl,
        pub previous: JorttV1EntitiesUrl,
        #[serde(rename = "self")]
        pub self_: JorttV1EntitiesUrl,
    }

    impl ::std::convert::From<&JorttV1EntitiesLink> for JorttV1EntitiesLink {
        fn from(value: &JorttV1EntitiesLink) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesLiquidAssetSummary`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "archived",
    ///    "balance",
    ///    "display_number",
    ///    "ledger_account_id",
    ///    "liquid_asset_type"
    ///  ],
    ///  "properties": {
    ///    "archived": {
    ///      "description": "Whether or not the item has been archived.",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "balance": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "display_number": {
    ///      "description": "Type describing the liquid asset. Can be one of the
    /// following: savings_account, credit_card, ideal, mollie, paypal,
    /// aandelen, other.\n",
    ///      "examples": [
    ///        "credit_card"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "ledger_account_id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "liquid_asset_type": {
    ///      "description": "Type describing the liquid asset. Can be one of the
    /// following: savings_account, credit_card, ideal, mollie, paypal,
    /// aandelen, other.\n",
    ///      "examples": [
    ///        "credit_card"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesLiquidAssetSummary {
        ///Whether or not the item has been archived.
        pub archived: bool,
        pub balance: JorttV1EntitiesAmount,
        ///Type describing the liquid asset. Can be one of the following:
        /// savings_account, credit_card, ideal, mollie, paypal, aandelen,
        /// other.
        pub display_number: ::std::string::String,
        ///Resource identifier (UUID)
        pub ledger_account_id: ::std::string::String,
        ///Type describing the liquid asset. Can be one of the following:
        /// savings_account, credit_card, ideal, mollie, paypal, aandelen,
        /// other.
        pub liquid_asset_type: ::std::string::String,
    }

    impl ::std::convert::From<&JorttV1EntitiesLiquidAssetSummary>
        for JorttV1EntitiesLiquidAssetSummary
    {
        fn from(value: &JorttV1EntitiesLiquidAssetSummary) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesLoonjournaalpost`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "afdrachtvermindering_speur_en_ontwikkelingswerk",
    ///    "bruto_loon",
    ///    "declaraties_algemeen",
    ///    "declaraties_auto_en_transportkosten",
    ///    "declaraties_kantoorkosten",
    ///    "declaraties_lunch_en_diner_representatiekosten",
    ///    "declaraties_reiskosten",
    ///    "declaraties_verkoopkosten",
    ///    "eindheffing_wkr",
    ///    "id",
    ///    "netto_inhoudingen",
    ///    "onbelaste_reiskostenvergoedingen",
    ///    "onbelaste_vergoedingen_gericht_vrijgesteld",
    ///    "onbelaste_vergoedingen_wkr",
    ///    "period_date",
    ///    "reservering_eindejaarsuitkering",
    ///    "reservering_vakantiegeld",
    ///    "te_betalen_eindejaarsuitkering",
    ///    "te_betalen_loonbeslag",
    ///    "te_betalen_nettolonen",
    ///    "te_betalen_pensioenpremies",
    ///    "te_betalen_sociale_lasten_loonbelasting",
    ///    "te_betalen_vakantiegeld",
    ///    "werkgeversdeel_pensioenkosten",
    ///    "werkgeversdeel_sociale_lasten"
    ///  ],
    ///  "properties": {
    ///    "afdrachtvermindering_speur_en_ontwikkelingswerk": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "bruto_loon": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "declaraties_algemeen": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "declaraties_auto_en_transportkosten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "declaraties_kantoorkosten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "declaraties_lunch_en_diner_representatiekosten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "declaraties_reiskosten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "declaraties_verkoopkosten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "eindheffing_wkr": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "netto_inhoudingen": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "onbelaste_reiskostenvergoedingen": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "onbelaste_vergoedingen_gericht_vrijgesteld": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "onbelaste_vergoedingen_wkr": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "period_date": {
    ///      "description": "Date of the Loonjournaalpost period, must be the
    /// first day of the month",
    ///      "examples": [
    ///        "2023-10-01"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "reservering_eindejaarsuitkering": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "reservering_vakantiegeld": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "te_betalen_eindejaarsuitkering": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "te_betalen_loonbeslag": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "te_betalen_nettolonen": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "te_betalen_pensioenpremies": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "te_betalen_sociale_lasten_loonbelasting": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "te_betalen_vakantiegeld": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "werkgeversdeel_pensioenkosten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "werkgeversdeel_sociale_lasten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesLoonjournaalpost {
        pub afdrachtvermindering_speur_en_ontwikkelingswerk: JorttV1EntitiesAmount,
        pub bruto_loon: JorttV1EntitiesAmount,
        pub declaraties_algemeen: JorttV1EntitiesAmount,
        pub declaraties_auto_en_transportkosten: JorttV1EntitiesAmount,
        pub declaraties_kantoorkosten: JorttV1EntitiesAmount,
        pub declaraties_lunch_en_diner_representatiekosten: JorttV1EntitiesAmount,
        pub declaraties_reiskosten: JorttV1EntitiesAmount,
        pub declaraties_verkoopkosten: JorttV1EntitiesAmount,
        pub eindheffing_wkr: JorttV1EntitiesAmount,
        ///Resource identifier (UUID)
        pub id: ::std::string::String,
        pub netto_inhoudingen: JorttV1EntitiesAmount,
        pub onbelaste_reiskostenvergoedingen: JorttV1EntitiesAmount,
        pub onbelaste_vergoedingen_gericht_vrijgesteld: JorttV1EntitiesAmount,
        pub onbelaste_vergoedingen_wkr: JorttV1EntitiesAmount,
        ///Date of the Loonjournaalpost period, must be the first day of the
        /// month
        pub period_date: ::chrono::naive::NaiveDate,
        pub reservering_eindejaarsuitkering: JorttV1EntitiesAmount,
        pub reservering_vakantiegeld: JorttV1EntitiesAmount,
        pub te_betalen_eindejaarsuitkering: JorttV1EntitiesAmount,
        pub te_betalen_loonbeslag: JorttV1EntitiesAmount,
        pub te_betalen_nettolonen: JorttV1EntitiesAmount,
        pub te_betalen_pensioenpremies: JorttV1EntitiesAmount,
        pub te_betalen_sociale_lasten_loonbelasting: JorttV1EntitiesAmount,
        pub te_betalen_vakantiegeld: JorttV1EntitiesAmount,
        pub werkgeversdeel_pensioenkosten: JorttV1EntitiesAmount,
        pub werkgeversdeel_sociale_lasten: JorttV1EntitiesAmount,
    }

    impl ::std::convert::From<&JorttV1EntitiesLoonjournaalpost> for JorttV1EntitiesLoonjournaalpost {
        fn from(value: &JorttV1EntitiesLoonjournaalpost) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesOrganization`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "address_city",
    ///    "address_country_code",
    ///    "address_country_name",
    ///    "address_postal_code",
    ///    "address_street",
    ///    "bank_account_bban",
    ///    "bank_account_iban",
    ///    "chamber_of_commerce_number",
    ///    "company_name",
    ///    "company_name_line_2",
    ///    "data_complete_for_sending_invoices",
    ///    "default_vat",
    ///    "has_mollie",
    ///    "has_peppol_access",
    ///    "id",
    ///    "invoice_from_email",
    ///    "invoice_from_email_confirmed",
    ///    "jortt_start_date",
    ///    "legal_form",
    ///    "one_stop_shop_enabled",
    ///    "owners",
    ///    "phonenumber",
    ///    "tax_registration_number",
    ///    "vat_type",
    ///    "website"
    ///  ],
    ///  "properties": {
    ///    "address_city": {
    ///      "description": "City of the address",
    ///      "examples": [
    ///        "Amsterdam"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_country_code": {
    ///      "description": "Country code of the address in [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2)\nformat\n",
    ///      "examples": [
    ///        "NL"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_country_name": {
    ///      "description": "Country name of the address",
    ///      "examples": [
    ///        "Nederland"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_postal_code": {
    ///      "description": "Postal code of the address",
    ///      "examples": [
    ///        "1012 RJ"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_street": {
    ///      "description": "Street and house number of the address",
    ///      "examples": [
    ///        "Nieuwezijds Voorburgwal 147"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "bank_account_bban": {
    ///      "description": "BBAN number of the account (some accounts have no
    /// IBAN, typically savings accounts)",
    ///      "examples": [
    ///        "123456789"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "bank_account_iban": {
    ///      "description": "IBAN number of the account",
    ///      "examples": [
    ///        "NL10BANK 1234 5678 90"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "chamber_of_commerce_number": {
    ///      "description": "Chamber of commerce number",
    ///      "examples": [
    ///        "12345678"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "company_name": {
    ///      "description": "Legal name of the company name",
    ///      "examples": [
    ///        "Jortt B.V."
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "company_name_line_2": {
    ///      "description": "Optional part of the name of the company",
    ///      "examples": [
    ///        "IT department"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "data_complete_for_sending_invoices": {
    ///      "description": "Is the data of the Organization complete for
    /// sending invoices, for example company address and such",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "default_vat": {
    ///      "description": "Default vat for this organization, contains a value
    /// string representing the vat fraction and a category string",
    ///      "examples": [
    ///        {
    ///          "category": "exempt",
    ///          "value": "0.0"
    ///        }
    ///      ],
    ///      "type": "object"
    ///    },
    ///    "has_mollie": {
    ///      "description": "Does this organization have a Mollie integration",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "has_peppol_access": {
    ///      "description": "Boolean indicating weather this organization has
    /// access to peppol",
    ///      "type": "boolean"
    ///    },
    ///    "id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "invoice_from_email": {
    ///      "description": "E-mail address used for sending invoices by this
    /// Organization",
    ///      "examples": [
    ///        "support@jortt.nl"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "invoice_from_email_confirmed": {
    ///      "description": "Is the e-mail address used for sending invoices by
    /// this Organization confirmed or not",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "jortt_start_date": {
    ///      "description": "Time this organization was created in Jortt",
    ///      "examples": [
    ///        "2026-01-28T13:53:16+01:00"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "legal_form": {
    ///      "description": "Legal form of the company",
    ///      "examples": [
    ///        "bv"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "bv",
    ///        "cooperatie",
    ///        "cv",
    ///        "eenmanszaak",
    ///        "kerkgenootschap",
    ///        "maatschap",
    ///        "nv",
    ///        "stichting",
    ///        "vereniging",
    ///        "vof"
    ///      ]
    ///    },
    ///    "one_stop_shop_enabled": {
    ///      "description": "Does this organization have one-stop-shop
    /// (éénloketsysteem) enabled",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "owners": {
    ///      "description": "A user that has access to this organization",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Jortt_V1_Entities_OrganizationUser"
    ///      }
    ///    },
    ///    "phonenumber": {
    ///      "description": "Phonennumber of the organization",
    ///      "examples": [
    ///        "+31 20 1234567"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "tax_registration_number": {
    ///      "description": "Tax registration number (Btw nummer)",
    ///      "examples": [
    ///        "NL999999999B01"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "vat_type": {
    ///      "description": "Company vat type, can be one of [vat,
    /// sometimes_vat, never_vat]",
    ///      "examples": [
    ///        "vat"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "website": {
    ///      "description": "Website of the organization",
    ///      "examples": [
    ///        "http://www.jortt.nl"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesOrganization {
        ///City of the address
        pub address_city: ::std::string::String,
        ///Country code of the address in [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2)
        ///format
        pub address_country_code: ::std::string::String,
        ///Country name of the address
        pub address_country_name: ::std::string::String,
        ///Postal code of the address
        pub address_postal_code: ::std::string::String,
        ///Street and house number of the address
        pub address_street: ::std::string::String,
        ///BBAN number of the account (some accounts have no IBAN, typically
        /// savings accounts)
        pub bank_account_bban: ::std::string::String,
        ///IBAN number of the account
        pub bank_account_iban: ::std::string::String,
        ///Chamber of commerce number
        pub chamber_of_commerce_number: ::std::string::String,
        ///Legal name of the company name
        pub company_name: ::std::string::String,
        ///Optional part of the name of the company
        pub company_name_line_2: ::std::string::String,
        ///Is the data of the Organization complete for sending invoices, for
        /// example company address and such
        pub data_complete_for_sending_invoices: bool,
        ///Default vat for this organization, contains a value string
        /// representing the vat fraction and a category string
        pub default_vat: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        ///Does this organization have a Mollie integration
        pub has_mollie: bool,
        ///Boolean indicating weather this organization has access to peppol
        pub has_peppol_access: bool,
        ///Resource identifier (UUID)
        pub id: ::std::string::String,
        ///E-mail address used for sending invoices by this Organization
        pub invoice_from_email: ::std::string::String,
        ///Is the e-mail address used for sending invoices by this Organization
        /// confirmed or not
        pub invoice_from_email_confirmed: bool,
        ///Time this organization was created in Jortt
        pub jortt_start_date: ::chrono::DateTime<::chrono::offset::Utc>,
        ///Legal form of the company
        pub legal_form: JorttV1EntitiesOrganizationLegalForm,
        ///Does this organization have one-stop-shop (éénloketsysteem) enabled
        pub one_stop_shop_enabled: bool,
        ///A user that has access to this organization
        pub owners: ::std::vec::Vec<JorttV1EntitiesOrganizationUser>,
        ///Phonennumber of the organization
        pub phonenumber: ::std::string::String,
        ///Tax registration number (Btw nummer)
        pub tax_registration_number: ::std::string::String,
        ///Company vat type, can be one of [vat, sometimes_vat, never_vat]
        pub vat_type: ::std::string::String,
        ///Website of the organization
        pub website: ::std::string::String,
    }

    impl ::std::convert::From<&JorttV1EntitiesOrganization> for JorttV1EntitiesOrganization {
        fn from(value: &JorttV1EntitiesOrganization) -> Self {
            value.clone()
        }
    }

    ///Legal form of the company
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Legal form of the company",
    ///  "examples": [
    ///    "bv"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "bv",
    ///    "cooperatie",
    ///    "cv",
    ///    "eenmanszaak",
    ///    "kerkgenootschap",
    ///    "maatschap",
    ///    "nv",
    ///    "stichting",
    ///    "vereniging",
    ///    "vof"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum JorttV1EntitiesOrganizationLegalForm {
        #[serde(rename = "bv")]
        Bv,
        #[serde(rename = "cooperatie")]
        Cooperatie,
        #[serde(rename = "cv")]
        Cv,
        #[serde(rename = "eenmanszaak")]
        Eenmanszaak,
        #[serde(rename = "kerkgenootschap")]
        Kerkgenootschap,
        #[serde(rename = "maatschap")]
        Maatschap,
        #[serde(rename = "nv")]
        Nv,
        #[serde(rename = "stichting")]
        Stichting,
        #[serde(rename = "vereniging")]
        Vereniging,
        #[serde(rename = "vof")]
        Vof,
    }

    impl ::std::convert::From<&Self> for JorttV1EntitiesOrganizationLegalForm {
        fn from(value: &JorttV1EntitiesOrganizationLegalForm) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for JorttV1EntitiesOrganizationLegalForm {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Bv => f.write_str("bv"),
                Self::Cooperatie => f.write_str("cooperatie"),
                Self::Cv => f.write_str("cv"),
                Self::Eenmanszaak => f.write_str("eenmanszaak"),
                Self::Kerkgenootschap => f.write_str("kerkgenootschap"),
                Self::Maatschap => f.write_str("maatschap"),
                Self::Nv => f.write_str("nv"),
                Self::Stichting => f.write_str("stichting"),
                Self::Vereniging => f.write_str("vereniging"),
                Self::Vof => f.write_str("vof"),
            }
        }
    }

    impl ::std::str::FromStr for JorttV1EntitiesOrganizationLegalForm {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "bv" => Ok(Self::Bv),
                "cooperatie" => Ok(Self::Cooperatie),
                "cv" => Ok(Self::Cv),
                "eenmanszaak" => Ok(Self::Eenmanszaak),
                "kerkgenootschap" => Ok(Self::Kerkgenootschap),
                "maatschap" => Ok(Self::Maatschap),
                "nv" => Ok(Self::Nv),
                "stichting" => Ok(Self::Stichting),
                "vereniging" => Ok(Self::Vereniging),
                "vof" => Ok(Self::Vof),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for JorttV1EntitiesOrganizationLegalForm {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for JorttV1EntitiesOrganizationLegalForm {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for JorttV1EntitiesOrganizationLegalForm {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///`JorttV1EntitiesOrganizationUser`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "full_name",
    ///    "id"
    ///  ],
    ///  "properties": {
    ///    "full_name": {
    ///      "description": "Name of the user",
    ///      "examples": [
    ///        "Jari Litmanen"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesOrganizationUser {
        ///Name of the user
        pub full_name: ::std::string::String,
        ///Resource identifier (UUID)
        pub id: ::std::string::String,
    }

    impl ::std::convert::From<&JorttV1EntitiesOrganizationUser> for JorttV1EntitiesOrganizationUser {
        fn from(value: &JorttV1EntitiesOrganizationUser) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesProfitAndLossSummary`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "end_date",
    ///    "possible_profit",
    ///    "total_kosten",
    ///    "total_opbrengsten"
    ///  ],
    ///  "properties": {
    ///    "end_date": {
    ///      "description": "The date up until the profit and loss values were
    /// calculated.",
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "possible_profit": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "total_kosten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "total_opbrengsten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesProfitAndLossSummary {
        ///The date up until the profit and loss values were calculated.
        pub end_date: ::chrono::naive::NaiveDate,
        pub possible_profit: JorttV1EntitiesAmount,
        pub total_kosten: JorttV1EntitiesAmount,
        pub total_opbrengsten: JorttV1EntitiesAmount,
    }

    impl ::std::convert::From<&JorttV1EntitiesProfitAndLossSummary>
        for JorttV1EntitiesProfitAndLossSummary
    {
        fn from(value: &JorttV1EntitiesProfitAndLossSummary) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesProject`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "aggregate_id",
    ///    "archived",
    ///    "created_at",
    ///    "customer_id",
    ///    "customer_record",
    ///    "default_hourly_rate",
    ///    "default_registration_description",
    ///    "description",
    ///    "is_internal",
    ///    "minutes_this_month",
    ///    "name",
    ///    "organization_id",
    ///    "reference",
    ///    "total_minutes",
    ///    "total_value",
    ///    "updated_at"
    ///  ],
    ///  "properties": {
    ///    "aggregate_id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "archived": {
    ///      "description": "Whether or not the item has been archived.",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "created_at": {
    ///      "description": "When the item was created",
    ///      "examples": [
    ///        "2020-02-23T00:00:00+01:00"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "customer_id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_record": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Customer"
    ///    },
    ///    "default_hourly_rate": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "default_registration_description": {
    ///      "description": "A string that can be used to prefill project
    /// registrations.\n",
    ///      "examples": [
    ///        "This project is fun"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "description": {
    ///      "description": "A string describing the project.\n",
    ///      "examples": [
    ///        "This project is fun"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "is_internal": {
    ///      "description": "Whether or not the project is an internal project.
    /// Internal projects are not attributed to customer.\n",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "minutes_this_month": {
    ///      "description": "The time logged to this project this month in
    /// minutes.\n",
    ///      "examples": [
    ///        20
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "name": {
    ///      "description": "The name of the project.\n",
    ///      "examples": [
    ///        "Jortt Logo Design"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "organization_id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "reference": {
    ///      "description": "Custom reference (for example an order ID)",
    ///      "examples": [
    ///        "123"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "total_minutes": {
    ///      "description": "The total time logged to this project in
    /// minutes.\n",
    ///      "examples": [
    ///        200
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "total_value": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "updated_at": {
    ///      "description": "When the item was updated",
    ///      "examples": [
    ///        "2020-02-23T00:00:00+01:00"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesProject {
        ///Resource identifier (UUID)
        pub aggregate_id: ::std::string::String,
        ///Whether or not the item has been archived.
        pub archived: bool,
        ///When the item was created
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        ///Resource identifier (UUID)
        pub customer_id: ::std::string::String,
        pub customer_record: JorttV1EntitiesCustomer,
        pub default_hourly_rate: JorttV1EntitiesAmount,
        ///A string that can be used to prefill project registrations.
        pub default_registration_description: ::std::string::String,
        ///A string describing the project.
        pub description: ::std::string::String,
        ///Whether or not the project is an internal project. Internal projects
        /// are not attributed to customer.
        pub is_internal: bool,
        ///The time logged to this project this month in minutes.
        pub minutes_this_month: i32,
        ///The name of the project.
        pub name: ::std::string::String,
        ///Resource identifier (UUID)
        pub organization_id: ::std::string::String,
        ///Custom reference (for example an order ID)
        pub reference: ::std::string::String,
        ///The total time logged to this project in minutes.
        pub total_minutes: i32,
        pub total_value: JorttV1EntitiesAmount,
        ///When the item was updated
        pub updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
    }

    impl ::std::convert::From<&JorttV1EntitiesProject> for JorttV1EntitiesProject {
        fn from(value: &JorttV1EntitiesProject) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesProjectLineItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "amount",
    ///    "created_at",
    ///    "date",
    ///    "description",
    ///    "invoice_id",
    ///    "line_item_id",
    ///    "line_item_type",
    ///    "organization_id",
    ///    "project_id",
    ///    "quantity",
    ///    "status",
    ///    "total_amount",
    ///    "updated_at",
    ///    "user_id",
    ///    "user_record"
    ///  ],
    ///  "properties": {
    ///    "amount": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "created_at": {
    ///      "description": "When the item was created",
    ///      "examples": [
    ///        "2020-02-23T00:00:00+01:00"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "date": {
    ///      "description": "The date that the line item was logged on.",
    ///      "examples": [
    ///        "2020-02-23T00:00:00+01:00"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "description": {
    ///      "description": "A string describing line item.\n",
    ///      "examples": [
    ///        "Work done today"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "invoice_id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "line_item_id": {
    ///      "description": "The line item's id.\n",
    ///      "examples": [
    ///        22
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "line_item_type": {
    ///      "description": "String representing the type of line item this is,
    /// can either be time_registration or cost.\n",
    ///      "examples": [
    ///        "time_registration"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "organization_id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "project_id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "quantity": {
    ///      "description": "The number of items as a string. For time
    /// registrations this is hours, for cost registrations it is a simple
    /// quantity\n",
    ///      "examples": [
    ///        "202"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "status": {
    ///      "description": "String indicating the line item's billing status.
    /// Can be one of [billable, invoiced, concept, nonbillable]\n",
    ///      "examples": [
    ///        "billable"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "total_amount": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "updated_at": {
    ///      "description": "When the item was updated",
    ///      "examples": [
    ///        "2020-02-23T00:00:00+01:00"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "user_id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "user_record": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_OrganizationUser"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesProjectLineItem {
        pub amount: JorttV1EntitiesAmount,
        ///When the item was created
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        ///The date that the line item was logged on.
        pub date: ::chrono::DateTime<::chrono::offset::Utc>,
        ///A string describing line item.
        pub description: ::std::string::String,
        ///Resource identifier (UUID)
        pub invoice_id: ::std::string::String,
        ///The line item's id.
        pub line_item_id: i32,
        ///String representing the type of line item this is, can either be
        /// time_registration or cost.
        pub line_item_type: ::std::string::String,
        ///Resource identifier (UUID)
        pub organization_id: ::std::string::String,
        ///Resource identifier (UUID)
        pub project_id: ::std::string::String,
        ///The number of items as a string. For time registrations this is
        /// hours, for cost registrations it is a simple quantity
        pub quantity: ::std::string::String,
        ///String indicating the line item's billing status. Can be one of
        /// [billable, invoiced, concept, nonbillable]
        pub status: ::std::string::String,
        pub total_amount: JorttV1EntitiesAmount,
        ///When the item was updated
        pub updated_at: ::chrono::DateTime<::chrono::offset::Utc>,
        ///Resource identifier (UUID)
        pub user_id: ::std::string::String,
        pub user_record: JorttV1EntitiesOrganizationUser,
    }

    impl ::std::convert::From<&JorttV1EntitiesProjectLineItem> for JorttV1EntitiesProjectLineItem {
        fn from(value: &JorttV1EntitiesProjectLineItem) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesProjectLineItemsSummary`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "costs_amount",
    ///    "date",
    ///    "due_amount",
    ///    "due_costs",
    ///    "due_minutes",
    ///    "total_amount",
    ///    "total_minutes"
    ///  ],
    ///  "properties": {
    ///    "costs_amount": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "date": {
    ///      "description": "A string indicating the date period for the given
    /// summary.\n",
    ///      "examples": [
    ///        "2024-06"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "due_amount": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "due_costs": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "due_minutes": {
    ///      "description": "The total number of billable minutes logged in the
    /// summary period.\n",
    ///      "examples": [
    ///        202
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "total_amount": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "total_minutes": {
    ///      "description": "The total number of minutes logged in the summary
    /// period.\n",
    ///      "examples": [
    ///        202
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesProjectLineItemsSummary {
        pub costs_amount: JorttV1EntitiesAmount,
        ///A string indicating the date period for the given summary.
        pub date: ::std::string::String,
        pub due_amount: JorttV1EntitiesAmount,
        pub due_costs: JorttV1EntitiesAmount,
        ///The total number of billable minutes logged in the summary period.
        pub due_minutes: i32,
        pub total_amount: JorttV1EntitiesAmount,
        ///The total number of minutes logged in the summary period.
        pub total_minutes: i32,
    }

    impl ::std::convert::From<&JorttV1EntitiesProjectLineItemsSummary>
        for JorttV1EntitiesProjectLineItemsSummary
    {
        fn from(value: &JorttV1EntitiesProjectLineItemsSummary) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_DownloadInvoicePdfResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Jortt_V1_Entities_Responses_DownloadInvoicePdfResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "type": "object",
    ///      "required": [
    ///        "download_location"
    ///      ],
    ///      "properties": {
    ///        "download_location": {
    ///          "description": "The link where you can download the invoice PDF
    /// in a data object.",
    ///          "examples": [
    ///            "https://files.jortt.nl/storage/042e407f-78d6-4dea-9ca9-5eca3097c220?type=attachment&filename=1.pdf"
    ///          ],
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesDownloadInvoicePdfResponse {
        pub data: JorttV1EntitiesResponsesDownloadInvoicePdfResponseData,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesDownloadInvoicePdfResponse>
        for JorttV1EntitiesResponsesDownloadInvoicePdfResponse
    {
        fn from(value: &JorttV1EntitiesResponsesDownloadInvoicePdfResponse) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesResponsesDownloadInvoicePdfResponseData`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "download_location"
    ///  ],
    ///  "properties": {
    ///    "download_location": {
    ///      "description": "The link where you can download the invoice PDF in
    /// a data object.",
    ///      "examples": [
    ///        "https://files.jortt.nl/storage/042e407f-78d6-4dea-9ca9-5eca3097c220?type=attachment&filename=1.pdf"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesDownloadInvoicePdfResponseData {
        ///The link where you can download the invoice PDF in a data object.
        pub download_location: ::std::string::String,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesDownloadInvoicePdfResponseData>
        for JorttV1EntitiesResponsesDownloadInvoicePdfResponseData
    {
        fn from(value: &JorttV1EntitiesResponsesDownloadInvoicePdfResponseData) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_GetCustomerDetailsResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Jortt_V1_Entities_Responses_GetCustomerDetailsResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_CustomerDetails"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesGetCustomerDetailsResponse {
        pub data: JorttV1EntitiesCustomerDetails,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesGetCustomerDetailsResponse>
        for JorttV1EntitiesResponsesGetCustomerDetailsResponse
    {
        fn from(value: &JorttV1EntitiesResponsesGetCustomerDetailsResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_GetCustomerResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Jortt_V1_Entities_Responses_GetCustomerResponse model",
    ///  "type": "object",
    ///  "required": [
    ///    "_links",
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "_links": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_EntityDetailLink"
    ///    },
    ///    "data": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Customer"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesGetCustomerResponse {
        pub data: JorttV1EntitiesCustomer,
        #[serde(rename = "_links")]
        pub links: JorttV1EntitiesEntityDetailLink,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesGetCustomerResponse>
        for JorttV1EntitiesResponsesGetCustomerResponse
    {
        fn from(value: &JorttV1EntitiesResponsesGetCustomerResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_GetFilePutUrlResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Jortt_V1_Entities_Responses_GetFilePutUrlResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "type": "object",
    ///      "required": [
    ///        "put_url"
    ///      ],
    ///      "properties": {
    ///        "put_url": {
    ///          "description": "An S3 url to PUT the file to",
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesGetFilePutUrlResponse {
        pub data: JorttV1EntitiesResponsesGetFilePutUrlResponseData,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesGetFilePutUrlResponse>
        for JorttV1EntitiesResponsesGetFilePutUrlResponse
    {
        fn from(value: &JorttV1EntitiesResponsesGetFilePutUrlResponse) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesResponsesGetFilePutUrlResponseData`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "put_url"
    ///  ],
    ///  "properties": {
    ///    "put_url": {
    ///      "description": "An S3 url to PUT the file to",
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesGetFilePutUrlResponseData {
        ///An S3 url to PUT the file to
        pub put_url: ::std::string::String,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesGetFilePutUrlResponseData>
        for JorttV1EntitiesResponsesGetFilePutUrlResponseData
    {
        fn from(value: &JorttV1EntitiesResponsesGetFilePutUrlResponseData) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_GetInvoiceLineItemSuggestionsResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description":
    /// "Jortt_V1_Entities_Responses_GetInvoiceLineItemSuggestionsResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "description": "Response object containing a summary of line items
    /// for the given project",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref":
    /// "#/components/schemas/Jortt_V1_Entities_InvoiceLineItemSuggestion"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesGetInvoiceLineItemSuggestionsResponse {
        ///Response object containing a summary of line items for the given
        /// project
        pub data: ::std::vec::Vec<JorttV1EntitiesInvoiceLineItemSuggestion>,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesGetInvoiceLineItemSuggestionsResponse>
        for JorttV1EntitiesResponsesGetInvoiceLineItemSuggestionsResponse
    {
        fn from(value: &JorttV1EntitiesResponsesGetInvoiceLineItemSuggestionsResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_GetInvoiceResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Jortt_V1_Entities_Responses_GetInvoiceResponse model",
    ///  "type": "object",
    ///  "required": [
    ///    "data",
    ///    "possible_actions"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Invoice"
    ///    },
    ///    "possible_actions": {
    ///      "description": "A list of strings indicating actions that can be
    /// taken with the associated invoice",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesGetInvoiceResponse {
        pub data: JorttV1EntitiesInvoice,
        ///A list of strings indicating actions that can be taken with the
        /// associated invoice
        pub possible_actions: ::std::vec::Vec<::std::string::String>,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesGetInvoiceResponse>
        for JorttV1EntitiesResponsesGetInvoiceResponse
    {
        fn from(value: &JorttV1EntitiesResponsesGetInvoiceResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_GetOrganizationResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Jortt_V1_Entities_Responses_GetOrganizationResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Organization"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesGetOrganizationResponse {
        pub data: JorttV1EntitiesOrganization,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesGetOrganizationResponse>
        for JorttV1EntitiesResponsesGetOrganizationResponse
    {
        fn from(value: &JorttV1EntitiesResponsesGetOrganizationResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_GetProjectLineItemResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Jortt_V1_Entities_Responses_GetProjectLineItemResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_ProjectLineItem"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesGetProjectLineItemResponse {
        pub data: JorttV1EntitiesProjectLineItem,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesGetProjectLineItemResponse>
        for JorttV1EntitiesResponsesGetProjectLineItemResponse
    {
        fn from(value: &JorttV1EntitiesResponsesGetProjectLineItemResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_GetProjectLineItemsSummaryResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description":
    /// "Jortt_V1_Entities_Responses_GetProjectLineItemsSummaryResponse model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref":
    /// "#/components/schemas/Jortt_V1_Entities_ProjectLineItemsSummary"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesGetProjectLineItemsSummaryResponse {
        pub data: JorttV1EntitiesProjectLineItemsSummary,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesGetProjectLineItemsSummaryResponse>
        for JorttV1EntitiesResponsesGetProjectLineItemsSummaryResponse
    {
        fn from(value: &JorttV1EntitiesResponsesGetProjectLineItemsSummaryResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_GetProjectResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Jortt_V1_Entities_Responses_GetProjectResponse model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Project"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesGetProjectResponse {
        pub data: JorttV1EntitiesProject,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesGetProjectResponse>
        for JorttV1EntitiesResponsesGetProjectResponse
    {
        fn from(value: &JorttV1EntitiesResponsesGetProjectResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_GetVatPercentagesForCustomerResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description":
    /// "Jortt_V1_Entities_Responses_GetVatPercentagesForCustomerResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref":
    /// "#/components/schemas/Jortt_V1_Entities_VatPercentagesForCustomer"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesGetVatPercentagesForCustomerResponse {
        pub data: JorttV1EntitiesVatPercentagesForCustomer,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesGetVatPercentagesForCustomerResponse>
        for JorttV1EntitiesResponsesGetVatPercentagesForCustomerResponse
    {
        fn from(value: &JorttV1EntitiesResponsesGetVatPercentagesForCustomerResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_ListCustomersResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Jortt_V1_Entities_Responses_ListCustomersResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "_links",
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "_links": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Link"
    ///    },
    ///    "data": {
    ///      "description": "Response object containing a list of Customers",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Jortt_V1_Entities_Customer"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesListCustomersResponse {
        ///Response object containing a list of Customers
        pub data: ::std::vec::Vec<JorttV1EntitiesCustomer>,
        #[serde(rename = "_links")]
        pub links: JorttV1EntitiesLink,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesListCustomersResponse>
        for JorttV1EntitiesResponsesListCustomersResponse
    {
        fn from(value: &JorttV1EntitiesResponsesListCustomersResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_ListInvoicesResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Jortt_V1_Entities_Responses_ListInvoicesResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "_links",
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "_links": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Link"
    ///    },
    ///    "data": {
    ///      "description": "Response object containing a list of Invoices",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Jortt_V1_Entities_Invoice"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesListInvoicesResponse {
        ///Response object containing a list of Invoices
        pub data: ::std::vec::Vec<JorttV1EntitiesInvoice>,
        #[serde(rename = "_links")]
        pub links: JorttV1EntitiesLink,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesListInvoicesResponse>
        for JorttV1EntitiesResponsesListInvoicesResponse
    {
        fn from(value: &JorttV1EntitiesResponsesListInvoicesResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_ListLabelsResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Jortt_V1_Entities_Responses_ListLabelsResponse model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "description": "Response object containing a list of Labels",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Jortt_V1_Entities_Label"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesListLabelsResponse {
        ///Response object containing a list of Labels
        pub data: ::std::vec::Vec<JorttV1EntitiesLabel>,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesListLabelsResponse>
        for JorttV1EntitiesResponsesListLabelsResponse
    {
        fn from(value: &JorttV1EntitiesResponsesListLabelsResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_ListLedgerAccountsResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Jortt_V1_Entities_Responses_ListLedgerAccountsResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "description": "Response object containing a list of Ledger
    /// Accounts",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Jortt_V1_Entities_LedgerAccount"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesListLedgerAccountsResponse {
        ///Response object containing a list of Ledger Accounts
        pub data: ::std::vec::Vec<JorttV1EntitiesLedgerAccount>,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesListLedgerAccountsResponse>
        for JorttV1EntitiesResponsesListLedgerAccountsResponse
    {
        fn from(value: &JorttV1EntitiesResponsesListLedgerAccountsResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_ListLoonjournaalpostenResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description":
    /// "Jortt_V1_Entities_Responses_ListLoonjournaalpostenResponse model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "description": "Response object containing a list of
    /// Loonjournaalposten",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Jortt_V1_Entities_Loonjournaalpost"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesListLoonjournaalpostenResponse {
        ///Response object containing a list of Loonjournaalposten
        pub data: ::std::vec::Vec<JorttV1EntitiesLoonjournaalpost>,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesListLoonjournaalpostenResponse>
        for JorttV1EntitiesResponsesListLoonjournaalpostenResponse
    {
        fn from(value: &JorttV1EntitiesResponsesListLoonjournaalpostenResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_ListProjectLineItemsResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description":
    /// "Jortt_V1_Entities_Responses_ListProjectLineItemsResponse model",
    ///  "type": "object",
    ///  "required": [
    ///    "_links",
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "_links": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Link"
    ///    },
    ///    "data": {
    ///      "description": "Response object containing a list of Project line
    /// items for a given project",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Jortt_V1_Entities_ProjectLineItem"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesListProjectLineItemsResponse {
        ///Response object containing a list of Project line items for a given
        /// project
        pub data: ::std::vec::Vec<JorttV1EntitiesProjectLineItem>,
        #[serde(rename = "_links")]
        pub links: JorttV1EntitiesLink,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesListProjectLineItemsResponse>
        for JorttV1EntitiesResponsesListProjectLineItemsResponse
    {
        fn from(value: &JorttV1EntitiesResponsesListProjectLineItemsResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_ListProjectsResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Jortt_V1_Entities_Responses_ListProjectsResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "_links",
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "_links": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Link"
    ///    },
    ///    "data": {
    ///      "description": "Response object containing a list of Projects",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Jortt_V1_Entities_Project"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesListProjectsResponse {
        ///Response object containing a list of Projects
        pub data: ::std::vec::Vec<JorttV1EntitiesProject>,
        #[serde(rename = "_links")]
        pub links: JorttV1EntitiesLink,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesListProjectsResponse>
        for JorttV1EntitiesResponsesListProjectsResponse
    {
        fn from(value: &JorttV1EntitiesResponsesListProjectsResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_ListTradenamesResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Jortt_V1_Entities_Responses_ListTradenamesResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "description": "Response object containing a list of Tradenames",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Jortt_V1_Entities_Tradename"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesListTradenamesResponse {
        ///Response object containing a list of Tradenames
        pub data: ::std::vec::Vec<JorttV1EntitiesTradename>,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesListTradenamesResponse>
        for JorttV1EntitiesResponsesListTradenamesResponse
    {
        fn from(value: &JorttV1EntitiesResponsesListTradenamesResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_NextPossibleInvoiceNumberResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description":
    /// "Jortt_V1_Entities_Responses_NextPossibleInvoiceNumberResponse model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "type": "object",
    ///      "required": [
    ///        "next_possible_invoice_number"
    ///      ],
    ///      "properties": {
    ///        "next_possible_invoice_number": {
    ///          "description": "The next possible invoice number.",
    ///          "examples": [
    ///            "202401-001"
    ///          ],
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesNextPossibleInvoiceNumberResponse {
        pub data: JorttV1EntitiesResponsesNextPossibleInvoiceNumberResponseData,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesNextPossibleInvoiceNumberResponse>
        for JorttV1EntitiesResponsesNextPossibleInvoiceNumberResponse
    {
        fn from(value: &JorttV1EntitiesResponsesNextPossibleInvoiceNumberResponse) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesResponsesNextPossibleInvoiceNumberResponseData`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "next_possible_invoice_number"
    ///  ],
    ///  "properties": {
    ///    "next_possible_invoice_number": {
    ///      "description": "The next possible invoice number.",
    ///      "examples": [
    ///        "202401-001"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesNextPossibleInvoiceNumberResponseData {
        ///The next possible invoice number.
        pub next_possible_invoice_number: ::std::string::String,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesNextPossibleInvoiceNumberResponseData>
        for JorttV1EntitiesResponsesNextPossibleInvoiceNumberResponseData
    {
        fn from(value: &JorttV1EntitiesResponsesNextPossibleInvoiceNumberResponseData) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_Reports_Summaries_GetBalancesResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description":
    /// "Jortt_V1_Entities_Responses_Reports_Summaries_GetBalancesResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_BalanceSummary"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesReportsSummariesGetBalancesResponse {
        pub data: JorttV1EntitiesBalanceSummary,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesReportsSummariesGetBalancesResponse>
        for JorttV1EntitiesResponsesReportsSummariesGetBalancesResponse
    {
        fn from(value: &JorttV1EntitiesResponsesReportsSummariesGetBalancesResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_Reports_Summaries_GetBtwResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description":
    /// "Jortt_V1_Entities_Responses_Reports_Summaries_GetBtwResponse model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "description": "Response object containing a list of summarized btw
    /// data up until the current date.",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Jortt_V1_Entities_BtwSummary"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesReportsSummariesGetBtwResponse {
        ///Response object containing a list of summarized btw data up until
        /// the current date.
        pub data: ::std::vec::Vec<JorttV1EntitiesBtwSummary>,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesReportsSummariesGetBtwResponse>
        for JorttV1EntitiesResponsesReportsSummariesGetBtwResponse
    {
        fn from(value: &JorttV1EntitiesResponsesReportsSummariesGetBtwResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_Reports_Summaries_GetCashAndBankResponse
    /// model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description":
    /// "Jortt_V1_Entities_Responses_Reports_Summaries_GetCashAndBankResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "description": "Response object containing a list of summarized
    /// cash and bank entities.",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref":
    /// "#/components/schemas/Jortt_V1_Entities_CashAndBankSummary"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesReportsSummariesGetCashAndBankResponse {
        ///Response object containing a list of summarized cash and bank
        /// entities.
        pub data: ::std::vec::Vec<JorttV1EntitiesCashAndBankSummary>,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesReportsSummariesGetCashAndBankResponse>
        for JorttV1EntitiesResponsesReportsSummariesGetCashAndBankResponse
    {
        fn from(value: &JorttV1EntitiesResponsesReportsSummariesGetCashAndBankResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_Reports_Summaries_GetInvoicesResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description":
    /// "Jortt_V1_Entities_Responses_Reports_Summaries_GetInvoicesResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_InvoicesSummary"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesReportsSummariesGetInvoicesResponse {
        pub data: JorttV1EntitiesInvoicesSummary,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesReportsSummariesGetInvoicesResponse>
        for JorttV1EntitiesResponsesReportsSummariesGetInvoicesResponse
    {
        fn from(value: &JorttV1EntitiesResponsesReportsSummariesGetInvoicesResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_Reports_Summaries_GetProfitAndLossReponse
    /// model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description":
    /// "Jortt_V1_Entities_Responses_Reports_Summaries_GetProfitAndLossReponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref":
    /// "#/components/schemas/Jortt_V1_Entities_ProfitAndLossSummary"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesReportsSummariesGetProfitAndLossReponse {
        pub data: JorttV1EntitiesProfitAndLossSummary,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesReportsSummariesGetProfitAndLossReponse>
        for JorttV1EntitiesResponsesReportsSummariesGetProfitAndLossReponse
    {
        fn from(value: &JorttV1EntitiesResponsesReportsSummariesGetProfitAndLossReponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_ResourceCreatedResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Jortt_V1_Entities_Responses_ResourceCreatedResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "type": "object",
    ///      "required": [
    ///        "id"
    ///      ],
    ///      "properties": {
    ///        "id": {
    ///          "description": "The identifier of the created resource",
    ///          "examples": [
    ///            "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///          ],
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesResourceCreatedResponse {
        pub data: JorttV1EntitiesResponsesResourceCreatedResponseData,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesResourceCreatedResponse>
        for JorttV1EntitiesResponsesResourceCreatedResponse
    {
        fn from(value: &JorttV1EntitiesResponsesResourceCreatedResponse) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesResponsesResourceCreatedResponseData`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "id"
    ///  ],
    ///  "properties": {
    ///    "id": {
    ///      "description": "The identifier of the created resource",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesResourceCreatedResponseData {
        ///The identifier of the created resource
        pub id: ::std::string::String,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesResourceCreatedResponseData>
        for JorttV1EntitiesResponsesResourceCreatedResponseData
    {
        fn from(value: &JorttV1EntitiesResponsesResourceCreatedResponseData) -> Self {
            value.clone()
        }
    }

    ///Jortt_V1_Entities_Responses_SendSettingsInvoiceResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Jortt_V1_Entities_Responses_SendSettingsInvoiceResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "type": "object",
    ///      "required": [
    ///        "default_attachments",
    ///        "default_mail_body",
    ///        "default_mail_subject",
    ///        "supported_attachment_types"
    ///      ],
    ///      "properties": {
    ///        "default_attachments": {
    ///          "description": "Response object containing a list of
    /// attachments",
    ///          "type": "array",
    ///          "items": {
    ///            "$ref": "#/components/schemas/Jortt_V1_Entities_File"
    ///          }
    ///        },
    ///        "default_mail_body": {
    ///          "description": "Default email body for this invoice.",
    ///          "type": "string"
    ///        },
    ///        "default_mail_subject": {
    ///          "description": "Default email subject for this invoice",
    ///          "type": "string"
    ///        },
    ///        "supported_attachment_types": {
    ///          "description": "The MIME type of the attachment",
    ///          "examples": [
    ///            "image/jpeg"
    ///          ],
    ///          "type": "string",
    ///          "enum": [
    ///            "image/bmp",
    ///            "image/x-windows-bmp",
    ///            "image/gif",
    ///            "image/jpeg",
    ///            "image/jpg",
    ///            "image/pjpeg",
    ///            "image/png",
    ///            "image/x-png",
    ///            "application/pdf",
    ///            "image/tif",
    ///            "image/x-tif",
    ///            "image/tiff",
    ///            "image/x-tiff",
    ///            "application/tif",
    ///            "application/x-tif",
    ///            "application/tiff",
    ///            "application/x-tiff",
    ///            "application/msword",
    ///            
    /// "application/vnd.openxmlformats-officedocument.wordprocessingml.
    /// document",
    ///            "application/vnd.ms-excel",
    ///            
    /// "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
    ///          ]
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesSendSettingsInvoiceResponse {
        pub data: JorttV1EntitiesResponsesSendSettingsInvoiceResponseData,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesSendSettingsInvoiceResponse>
        for JorttV1EntitiesResponsesSendSettingsInvoiceResponse
    {
        fn from(value: &JorttV1EntitiesResponsesSendSettingsInvoiceResponse) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesResponsesSendSettingsInvoiceResponseData`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "default_attachments",
    ///    "default_mail_body",
    ///    "default_mail_subject",
    ///    "supported_attachment_types"
    ///  ],
    ///  "properties": {
    ///    "default_attachments": {
    ///      "description": "Response object containing a list of attachments",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Jortt_V1_Entities_File"
    ///      }
    ///    },
    ///    "default_mail_body": {
    ///      "description": "Default email body for this invoice.",
    ///      "type": "string"
    ///    },
    ///    "default_mail_subject": {
    ///      "description": "Default email subject for this invoice",
    ///      "type": "string"
    ///    },
    ///    "supported_attachment_types": {
    ///      "description": "The MIME type of the attachment",
    ///      "examples": [
    ///        "image/jpeg"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "image/bmp",
    ///        "image/x-windows-bmp",
    ///        "image/gif",
    ///        "image/jpeg",
    ///        "image/jpg",
    ///        "image/pjpeg",
    ///        "image/png",
    ///        "image/x-png",
    ///        "application/pdf",
    ///        "image/tif",
    ///        "image/x-tif",
    ///        "image/tiff",
    ///        "image/x-tiff",
    ///        "application/tif",
    ///        "application/x-tif",
    ///        "application/tiff",
    ///        "application/x-tiff",
    ///        "application/msword",
    ///        "application/vnd.openxmlformats-officedocument.wordprocessingml.
    /// document",
    ///        "application/vnd.ms-excel",
    ///        "application/vnd.openxmlformats-officedocument.spreadsheetml.
    /// sheet"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesResponsesSendSettingsInvoiceResponseData {
        ///Response object containing a list of attachments
        pub default_attachments: ::std::vec::Vec<JorttV1EntitiesFile>,
        ///Default email body for this invoice.
        pub default_mail_body: ::std::string::String,
        ///Default email subject for this invoice
        pub default_mail_subject: ::std::string::String,
        ///The MIME type of the attachment
        pub supported_attachment_types:
            JorttV1EntitiesResponsesSendSettingsInvoiceResponseDataSupportedAttachmentTypes,
    }

    impl ::std::convert::From<&JorttV1EntitiesResponsesSendSettingsInvoiceResponseData>
        for JorttV1EntitiesResponsesSendSettingsInvoiceResponseData
    {
        fn from(value: &JorttV1EntitiesResponsesSendSettingsInvoiceResponseData) -> Self {
            value.clone()
        }
    }

    ///The MIME type of the attachment
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The MIME type of the attachment",
    ///  "examples": [
    ///    "image/jpeg"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "image/bmp",
    ///    "image/x-windows-bmp",
    ///    "image/gif",
    ///    "image/jpeg",
    ///    "image/jpg",
    ///    "image/pjpeg",
    ///    "image/png",
    ///    "image/x-png",
    ///    "application/pdf",
    ///    "image/tif",
    ///    "image/x-tif",
    ///    "image/tiff",
    ///    "image/x-tiff",
    ///    "application/tif",
    ///    "application/x-tif",
    ///    "application/tiff",
    ///    "application/x-tiff",
    ///    "application/msword",
    ///    "application/vnd.openxmlformats-officedocument.wordprocessingml.
    /// document",
    ///    "application/vnd.ms-excel",
    ///    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum JorttV1EntitiesResponsesSendSettingsInvoiceResponseDataSupportedAttachmentTypes {
        #[serde(rename = "image/bmp")]
        ImageBmp,
        #[serde(rename = "image/x-windows-bmp")]
        ImageXWindowsBmp,
        #[serde(rename = "image/gif")]
        ImageGif,
        #[serde(rename = "image/jpeg")]
        ImageJpeg,
        #[serde(rename = "image/jpg")]
        ImageJpg,
        #[serde(rename = "image/pjpeg")]
        ImagePjpeg,
        #[serde(rename = "image/png")]
        ImagePng,
        #[serde(rename = "image/x-png")]
        ImageXPng,
        #[serde(rename = "application/pdf")]
        ApplicationPdf,
        #[serde(rename = "image/tif")]
        ImageTif,
        #[serde(rename = "image/x-tif")]
        ImageXTif,
        #[serde(rename = "image/tiff")]
        ImageTiff,
        #[serde(rename = "image/x-tiff")]
        ImageXTiff,
        #[serde(rename = "application/tif")]
        ApplicationTif,
        #[serde(rename = "application/x-tif")]
        ApplicationXTif,
        #[serde(rename = "application/tiff")]
        ApplicationTiff,
        #[serde(rename = "application/x-tiff")]
        ApplicationXTiff,
        #[serde(rename = "application/msword")]
        ApplicationMsword,
        #[serde(
            rename = "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        )]
        ApplicationVndOpenxmlformatsOfficedocumentWordprocessingmlDocument,
        #[serde(rename = "application/vnd.ms-excel")]
        ApplicationVndMsExcel,
        #[serde(rename = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")]
        ApplicationVndOpenxmlformatsOfficedocumentSpreadsheetmlSheet,
    }

    impl ::std::convert::From<&Self>
        for JorttV1EntitiesResponsesSendSettingsInvoiceResponseDataSupportedAttachmentTypes
    {
        fn from(
            value: &JorttV1EntitiesResponsesSendSettingsInvoiceResponseDataSupportedAttachmentTypes,
        ) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display
        for JorttV1EntitiesResponsesSendSettingsInvoiceResponseDataSupportedAttachmentTypes
    {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::ImageBmp => f.write_str("image/bmp"),
                Self::ImageXWindowsBmp => f.write_str("image/x-windows-bmp"),
                Self::ImageGif => f.write_str("image/gif"),
                Self::ImageJpeg => f.write_str("image/jpeg"),
                Self::ImageJpg => f.write_str("image/jpg"),
                Self::ImagePjpeg => f.write_str("image/pjpeg"),
                Self::ImagePng => f.write_str("image/png"),
                Self::ImageXPng => f.write_str("image/x-png"),
                Self::ApplicationPdf => f.write_str("application/pdf"),
                Self::ImageTif => f.write_str("image/tif"),
                Self::ImageXTif => f.write_str("image/x-tif"),
                Self::ImageTiff => f.write_str("image/tiff"),
                Self::ImageXTiff => f.write_str("image/x-tiff"),
                Self::ApplicationTif => f.write_str("application/tif"),
                Self::ApplicationXTif => f.write_str("application/x-tif"),
                Self::ApplicationTiff => f.write_str("application/tiff"),
                Self::ApplicationXTiff => f.write_str("application/x-tiff"),
                Self::ApplicationMsword => f.write_str("application/msword"),
                Self::ApplicationVndOpenxmlformatsOfficedocumentWordprocessingmlDocument => f
                    .write_str(
                        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
                    ),
                Self::ApplicationVndMsExcel => f.write_str("application/vnd.ms-excel"),
                Self::ApplicationVndOpenxmlformatsOfficedocumentSpreadsheetmlSheet => {
                    f.write_str("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")
                }
            }
        }
    }

    impl ::std::str::FromStr
        for JorttV1EntitiesResponsesSendSettingsInvoiceResponseDataSupportedAttachmentTypes
    {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "image/bmp" => Ok(Self::ImageBmp),
                "image/x-windows-bmp" => Ok(Self::ImageXWindowsBmp),
                "image/gif" => Ok(Self::ImageGif),
                "image/jpeg" => Ok(Self::ImageJpeg),
                "image/jpg" => Ok(Self::ImageJpg),
                "image/pjpeg" => Ok(Self::ImagePjpeg),
                "image/png" => Ok(Self::ImagePng),
                "image/x-png" => Ok(Self::ImageXPng),
                "application/pdf" => Ok(Self::ApplicationPdf),
                "image/tif" => Ok(Self::ImageTif),
                "image/x-tif" => Ok(Self::ImageXTif),
                "image/tiff" => Ok(Self::ImageTiff),
                "image/x-tiff" => Ok(Self::ImageXTiff),
                "application/tif" => Ok(Self::ApplicationTif),
                "application/x-tif" => Ok(Self::ApplicationXTif),
                "application/tiff" => Ok(Self::ApplicationTiff),
                "application/x-tiff" => Ok(Self::ApplicationXTiff),
                "application/msword" => Ok(Self::ApplicationMsword),
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => {
                    Ok(Self::ApplicationVndOpenxmlformatsOfficedocumentWordprocessingmlDocument)
                }
                "application/vnd.ms-excel" => Ok(Self::ApplicationVndMsExcel),
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => {
                    Ok(Self::ApplicationVndOpenxmlformatsOfficedocumentSpreadsheetmlSheet)
                }
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str>
        for JorttV1EntitiesResponsesSendSettingsInvoiceResponseDataSupportedAttachmentTypes
    {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String>
        for JorttV1EntitiesResponsesSendSettingsInvoiceResponseDataSupportedAttachmentTypes
    {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String>
        for JorttV1EntitiesResponsesSendSettingsInvoiceResponseDataSupportedAttachmentTypes
    {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///`JorttV1EntitiesTradename`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "address_city",
    ///    "address_country_code",
    ///    "address_postal_code",
    ///    "address_street",
    ///    "bank_account_in_the_name_of",
    ///    "bic",
    ///    "company_name",
    ///    "company_name_line_2",
    ///    "finance_email",
    ///    "iban",
    ///    "id",
    ///    "phonenumber"
    ///  ],
    ///  "properties": {
    ///    "address_city": {
    ///      "type": "string"
    ///    },
    ///    "address_country_code": {
    ///      "type": "string"
    ///    },
    ///    "address_postal_code": {
    ///      "type": "string"
    ///    },
    ///    "address_street": {
    ///      "type": "string"
    ///    },
    ///    "bank_account_in_the_name_of": {
    ///      "type": "string"
    ///    },
    ///    "bic": {
    ///      "type": "string"
    ///    },
    ///    "company_name": {
    ///      "type": "string"
    ///    },
    ///    "company_name_line_2": {
    ///      "type": "string"
    ///    },
    ///    "finance_email": {
    ///      "type": "string"
    ///    },
    ///    "iban": {
    ///      "type": "string"
    ///    },
    ///    "id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "phonenumber": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesTradename {
        pub address_city: ::std::string::String,
        pub address_country_code: ::std::string::String,
        pub address_postal_code: ::std::string::String,
        pub address_street: ::std::string::String,
        pub bank_account_in_the_name_of: ::std::string::String,
        pub bic: ::std::string::String,
        pub company_name: ::std::string::String,
        pub company_name_line_2: ::std::string::String,
        pub finance_email: ::std::string::String,
        pub iban: ::std::string::String,
        ///Resource identifier (UUID)
        pub id: ::std::string::String,
        pub phonenumber: ::std::string::String,
    }

    impl ::std::convert::From<&JorttV1EntitiesTradename> for JorttV1EntitiesTradename {
        fn from(value: &JorttV1EntitiesTradename) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesUrl`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "href",
    ///    "type"
    ///  ],
    ///  "properties": {
    ///    "href": {
    ///      "description": "The URL.",
    ///      "examples": [
    ///        "https://api.jortt.nl/customers?page=1"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "type": {
    ///      "description": "The content type of the URL.",
    ///      "type": "string",
    ///      "enum": [
    ///        "application/json",
    ///        "text/html"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesUrl {
        ///The URL.
        pub href: ::std::string::String,
        ///The content type of the URL.
        #[serde(rename = "type")]
        pub type_: JorttV1EntitiesUrlType,
    }

    impl ::std::convert::From<&JorttV1EntitiesUrl> for JorttV1EntitiesUrl {
        fn from(value: &JorttV1EntitiesUrl) -> Self {
            value.clone()
        }
    }

    ///The content type of the URL.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The content type of the URL.",
    ///  "type": "string",
    ///  "enum": [
    ///    "application/json",
    ///    "text/html"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum JorttV1EntitiesUrlType {
        #[serde(rename = "application/json")]
        ApplicationJson,
        #[serde(rename = "text/html")]
        TextHtml,
    }

    impl ::std::convert::From<&Self> for JorttV1EntitiesUrlType {
        fn from(value: &JorttV1EntitiesUrlType) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for JorttV1EntitiesUrlType {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::ApplicationJson => f.write_str("application/json"),
                Self::TextHtml => f.write_str("text/html"),
            }
        }
    }

    impl ::std::str::FromStr for JorttV1EntitiesUrlType {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "application/json" => Ok(Self::ApplicationJson),
                "text/html" => Ok(Self::TextHtml),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for JorttV1EntitiesUrlType {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for JorttV1EntitiesUrlType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for JorttV1EntitiesUrlType {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///`JorttV1EntitiesVatPercentages`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "reduced_rate",
    ///    "standard_rate"
    ///  ],
    ///  "properties": {
    ///    "reduced_rate": {
    ///      "description": "array of VAT percentages",
    ///      "examples": [
    ///        [
    ///          "19.0",
    ///          "12.0"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "standard_rate": {
    ///      "description": "VAT percentage as a string",
    ///      "examples": [
    ///        "21.0"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesVatPercentages {
        ///array of VAT percentages
        pub reduced_rate: ::std::vec::Vec<::std::string::String>,
        ///VAT percentage as a string
        pub standard_rate: ::std::string::String,
    }

    impl ::std::convert::From<&JorttV1EntitiesVatPercentages> for JorttV1EntitiesVatPercentages {
        fn from(value: &JorttV1EntitiesVatPercentages) -> Self {
            value.clone()
        }
    }

    ///`JorttV1EntitiesVatPercentagesForCustomer`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "id",
    ///    "vat_percentages"
    ///  ],
    ///  "properties": {
    ///    "id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "vat_percentages": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_VatPercentages"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV1EntitiesVatPercentagesForCustomer {
        ///Resource identifier (UUID)
        pub id: ::std::string::String,
        pub vat_percentages: JorttV1EntitiesVatPercentages,
    }

    impl ::std::convert::From<&JorttV1EntitiesVatPercentagesForCustomer>
        for JorttV1EntitiesVatPercentagesForCustomer
    {
        fn from(value: &JorttV1EntitiesVatPercentagesForCustomer) -> Self {
            value.clone()
        }
    }

    ///Jortt_V2_Invoicing_Customers_Responses_GetVatPercentagesForCustomerResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description":
    /// "Jortt_V2_Invoicing_Customers_Responses_GetVatPercentagesForCustomerResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref":
    /// "#/components/schemas/
    /// Jortt_V2_Invoicing_Entities_VatPercentagesForCustomer"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV2InvoicingCustomersResponsesGetVatPercentagesForCustomerResponse {
        pub data: JorttV2InvoicingEntitiesVatPercentagesForCustomer,
    }

    impl
        ::std::convert::From<
            &JorttV2InvoicingCustomersResponsesGetVatPercentagesForCustomerResponse,
        > for JorttV2InvoicingCustomersResponsesGetVatPercentagesForCustomerResponse
    {
        fn from(
            value: &JorttV2InvoicingCustomersResponsesGetVatPercentagesForCustomerResponse,
        ) -> Self {
            value.clone()
        }
    }

    ///`JorttV2InvoicingEntitiesInvoice`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "created_at",
    ///    "credit_invoice_ids",
    ///    "credited_invoice_id",
    ///    "customer_address_city",
    ///    "customer_address_country_code",
    ///    "customer_address_country_name",
    ///    "customer_address_extra_information",
    ///    "customer_address_postal_code",
    ///    "customer_address_street",
    ///    "customer_attn",
    ///    "customer_company_name",
    ///    "customer_id",
    ///    "customer_in_eu",
    ///    "customer_is_private",
    ///    "customer_mail_cc_addresses",
    ///    "customer_mail_to",
    ///    "customer_reference",
    ///    "customer_vat_number",
    ///    "customer_vat_shifted",
    ///    "discounts",
    ///    "id",
    ///    "introduction",
    ///    "invoice_date",
    ///    "invoice_date_sent",
    ///    "invoice_delivery_period",
    ///    "invoice_delivery_period_end",
    ///    "invoice_due_amount",
    ///    "invoice_due_date",
    ///    "invoice_marked_free_of_vat",
    ///    "invoice_number",
    ///    "invoice_status",
    ///    "invoice_total",
    ///    "invoice_total_incl_vat",
    ///    "language",
    ///    "last_reminded_at",
    ///    "line_items",
    ///    "net_amounts",
    ///    "number_of_reminders_sent",
    ///    "payment_method",
    ///    "peppol_status",
    ///    "reference",
    ///    "remarks",
    ///    "send_method",
    ///    "tradename_id"
    ///  ],
    ///  "properties": {
    ///    "created_at": {
    ///      "description": "When the Invoice was created",
    ///      "examples": [
    ///        "2020-02-23T00:00:00+01:00"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "credit_invoice_ids": {
    ///      "description": "The ids of the invoices this Invoice is credited
    /// by",
    ///      "examples": [
    ///        ""
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "credited_invoice_id": {
    ///      "description": "Resource identifier (UUID) of the credited
    /// Invoice",
    ///      "examples": [
    ///        "4c23005c-ccd3-4294-bde6-24c726aa8810"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_address_city": {
    ///      "description": "City of the address of a Customer (required when
    /// `is_private` is `false`)",
    ///      "examples": [
    ///        "Amsterdam"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_address_country_code": {
    ///      "description": "Country code of a Customer in [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2)\nformat (required when `is_private` is `false`, defaults to `NL`)\n",
    ///      "examples": [
    ///        "NL"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_address_country_name": {
    ///      "description": "Country name of a Customer (applicable when
    /// `is_private` is `false`, defaults to `NL`)",
    ///      "examples": [
    ///        "Nederland"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_address_extra_information": {
    ///      "description": "Extra line of Customer address information",
    ///      "examples": [
    ///        "2nd floor"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_address_postal_code": {
    ///      "description": "Postal code of the address of a Customer (required
    /// when `is_private` is `false`)",
    ///      "examples": [
    ///        "1012 AB"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_address_street": {
    ///      "description": "Street and house number of the address of a
    /// Customer (required when `is_private` is `false`)",
    ///      "examples": [
    ///        "Rozengracht 75a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_attn": {
    ///      "description": "To the attention of",
    ///      "examples": [
    ///        "Finance Department"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_company_name": {
    ///      "description": "Either a company name (when `is_private` is `false`) or a private person's full name (when `is_private` is `true`)",
    ///      "examples": [
    ///        "Jortt"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_in_eu": {
    ///      "description": "Whether or not the Customer is in the EU (at the
    /// time of sending the Invoice)",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "customer_is_private": {
    ///      "description": "Whether this Customer is a private person (`true`)
    /// or a company (`false`)",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "customer_mail_cc_addresses": {
    ///      "description": "An array of e-mail addresses to CC when the Invoice
    /// is sent",
    ///      "examples": [
    ///        [
    ///          "example@email.com",
    ///          "example2@email.com"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "customer_mail_to": {
    ///      "description": "E-mail address to send the Invoice to",
    ///      "examples": [
    ///        "example@email.com"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_reference": {
    ///      "description": "Custom reference (for example the ID of a customer
    /// in an external CRM)",
    ///      "examples": [
    ///        "BX123-123"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_vat_number": {
    ///      "description": "The VAT number (BTW-nummer) of a Customer (applicable when `is_private` is `false` and `shift_vat` is\n`true`)\n",
    ///      "examples": [
    ///        "NL000099998B57"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_vat_shifted": {
    ///      "description": "Whether or not to shift the VAT for a Customer
    /// (applicable when `is_private` is `false`)",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "discounts": {
    ///      "description": "discounts applied to the invoice",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Jortt_V1_Entities_Discount"
    ///      }
    ///    },
    ///    "id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "introduction": {
    ///      "description": "Comments printed on the Invoice (above the line
    /// items)",
    ///      "examples": [
    ///        "example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "invoice_date": {
    ///      "description": "Date of the Invoice (determines the VAT period)",
    ///      "examples": [
    ///        "2020-02-23"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "invoice_date_sent": {
    ///      "description": "When the Invoice was sent",
    ///      "examples": [
    ///        "2020-02-23"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "invoice_delivery_period": {
    ///      "description": "Determines the profit and loss period start date of
    /// this Invoice. If `delivery_period_end` is not present the period is one
    /// month. **Required** if `delivery_period_end` is present.\n",
    ///      "examples": [
    ///        "2020-02-01"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "invoice_delivery_period_end": {
    ///      "description": "Determines the profit and loss period end date of
    /// this Invoice",
    ///      "examples": [
    ///        "2020-02-01"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "invoice_due_amount": {
    ///      "$ref": "#/components/schemas/Jortt_V2_Shared_Entities_Amount"
    ///    },
    ///    "invoice_due_date": {
    ///      "description": "When the Invoice should be paid",
    ///      "examples": [
    ///        "2020-03-22"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "invoice_marked_free_of_vat": {
    ///      "description": "Whether or not an Invoice is marked as having no
    /// VAT",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "invoice_number": {
    ///      "description": "The generated unique Invoice number for this
    /// Invoice (only set when an Invoice is sent)\n",
    ///      "examples": [
    ///        "202001-002"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "invoice_status": {
    ///      "description": "The status of an Invoice",
    ///      "examples": [
    ///        "draft"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "draft",
    ///        "sent"
    ///      ]
    ///    },
    ///    "invoice_total": {
    ///      "$ref": "#/components/schemas/Jortt_V2_Shared_Entities_Amount"
    ///    },
    ///    "invoice_total_incl_vat": {
    ///      "$ref": "#/components/schemas/Jortt_V2_Shared_Entities_Amount"
    ///    },
    ///    "language": {
    ///      "description": "The language in which the Invoice will be
    /// translated",
    ///      "examples": [
    ///        "nl"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "nl",
    ///        "de",
    ///        "en",
    ///        "fr",
    ///        "es"
    ///      ]
    ///    },
    ///    "last_reminded_at": {
    ///      "description": "When the last reminder was sent to the Customer",
    ///      "examples": [
    ///        "2026-01-28"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "line_items": {
    ///      "description": "line items of the invoice",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref":
    /// "#/components/schemas/Jortt_V2_Invoicing_Entities_LineItem"
    ///      }
    ///    },
    ///    "net_amounts": {
    ///      "description": "Whether or not VAT is included in the
    /// `amount_per_unit` in the line item (this is typically used
    /// when\ninvoicing a private person rather than a company)\n",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "number_of_reminders_sent": {
    ///      "description": "Number of reminders sent to the Customer",
    ///      "examples": [
    ///        0
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "payment_method": {
    ///      "description": "How the Invoice can be paid. Determines the payment instructions printed on the Invoice. Choose from:\n  - `already_paid` when the Invoice has already been paid. No payment instructions will be printed on the Invoice.\n  - `pay_later` will print payment instructions on the Invoice.\n  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com). Only for Jortt Plus users.\n\nThe default is `pay_later`.\n",
    ///      "examples": [
    ///        "pay_later"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "pay_later",
    ///        "direct_debit",
    ///        "already_paid"
    ///      ]
    ///    },
    ///    "peppol_status": {
    ///      "description": "A string reflecting the Peppol status of the
    /// invoice. Null if not sent via Peppol.",
    ///      "type": "string"
    ///    },
    ///    "reference": {
    ///      "description": "Custom reference (for example an order ID)",
    ///      "examples": [
    ///        "123"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "remarks": {
    ///      "description": "Remarks printed on the Invoice (under the line
    /// items)",
    ///      "examples": [
    ///        "example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "send_method": {
    ///      "description": "How the Invoice should be sent",
    ///      "examples": [
    ///        "email"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "email",
    ///        "peppol",
    ///        "self"
    ///      ]
    ///    },
    ///    "tradename_id": {
    ///      "description": "The ID of the Tradename used for this Invoice. It
    /// should a resource identifier (UUID). If not set the default Organization
    /// will be used.\n",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV2InvoicingEntitiesInvoice {
        ///When the Invoice was created
        pub created_at: ::chrono::DateTime<::chrono::offset::Utc>,
        ///The ids of the invoices this Invoice is credited by
        pub credit_invoice_ids: ::std::string::String,
        ///Resource identifier (UUID) of the credited Invoice
        pub credited_invoice_id: ::std::string::String,
        ///City of the address of a Customer (required when `is_private` is
        /// `false`)
        pub customer_address_city: ::std::string::String,
        ///Country code of a Customer in [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2)
        ///format (required when `is_private` is `false`, defaults to `NL`)
        pub customer_address_country_code: ::std::string::String,
        ///Country name of a Customer (applicable when `is_private` is `false`,
        /// defaults to `NL`)
        pub customer_address_country_name: ::std::string::String,
        ///Extra line of Customer address information
        pub customer_address_extra_information: ::std::string::String,
        ///Postal code of the address of a Customer (required when `is_private`
        /// is `false`)
        pub customer_address_postal_code: ::std::string::String,
        ///Street and house number of the address of a Customer (required when
        /// `is_private` is `false`)
        pub customer_address_street: ::std::string::String,
        ///To the attention of
        pub customer_attn: ::std::string::String,
        ///Either a company name (when `is_private` is `false`) or a private
        /// person's full name (when `is_private` is `true`)
        pub customer_company_name: ::std::string::String,
        ///Resource identifier (UUID)
        pub customer_id: ::std::string::String,
        ///Whether or not the Customer is in the EU (at the time of sending the
        /// Invoice)
        pub customer_in_eu: bool,
        ///Whether this Customer is a private person (`true`) or a company
        /// (`false`)
        pub customer_is_private: bool,
        ///An array of e-mail addresses to CC when the Invoice is sent
        pub customer_mail_cc_addresses: ::std::vec::Vec<::std::string::String>,
        ///E-mail address to send the Invoice to
        pub customer_mail_to: ::std::string::String,
        ///Custom reference (for example the ID of a customer in an external
        /// CRM)
        pub customer_reference: ::std::string::String,
        ///The VAT number (BTW-nummer) of a Customer (applicable when
        /// `is_private` is `false` and `shift_vat` is `true`)
        pub customer_vat_number: ::std::string::String,
        ///Whether or not to shift the VAT for a Customer (applicable when
        /// `is_private` is `false`)
        pub customer_vat_shifted: bool,
        ///discounts applied to the invoice
        pub discounts: ::std::vec::Vec<JorttV1EntitiesDiscount>,
        ///Resource identifier (UUID)
        pub id: ::std::string::String,
        ///Comments printed on the Invoice (above the line items)
        pub introduction: ::std::string::String,
        ///Date of the Invoice (determines the VAT period)
        pub invoice_date: ::chrono::naive::NaiveDate,
        ///When the Invoice was sent
        pub invoice_date_sent: ::chrono::naive::NaiveDate,
        ///Determines the profit and loss period start date of this Invoice. If
        /// `delivery_period_end` is not present the period is one month.
        /// **Required** if `delivery_period_end` is present.
        pub invoice_delivery_period: ::chrono::naive::NaiveDate,
        ///Determines the profit and loss period end date of this Invoice
        pub invoice_delivery_period_end: ::chrono::naive::NaiveDate,
        pub invoice_due_amount: JorttV2SharedEntitiesAmount,
        ///When the Invoice should be paid
        pub invoice_due_date: ::chrono::naive::NaiveDate,
        ///Whether or not an Invoice is marked as having no VAT
        pub invoice_marked_free_of_vat: bool,
        ///The generated unique Invoice number for this Invoice (only set when
        /// an Invoice is sent)
        pub invoice_number: ::std::string::String,
        ///The status of an Invoice
        pub invoice_status: JorttV2InvoicingEntitiesInvoiceInvoiceStatus,
        pub invoice_total: JorttV2SharedEntitiesAmount,
        pub invoice_total_incl_vat: JorttV2SharedEntitiesAmount,
        ///The language in which the Invoice will be translated
        pub language: JorttV2InvoicingEntitiesInvoiceLanguage,
        ///When the last reminder was sent to the Customer
        pub last_reminded_at: ::chrono::naive::NaiveDate,
        ///line items of the invoice
        pub line_items: ::std::vec::Vec<JorttV2InvoicingEntitiesLineItem>,
        ///Whether or not VAT is included in the `amount_per_unit` in the line
        /// item (this is typically used when invoicing a private person
        /// rather than a company)
        pub net_amounts: bool,
        ///Number of reminders sent to the Customer
        pub number_of_reminders_sent: i32,
        ///How the Invoice can be paid. Determines the payment instructions
        /// printed on the Invoice. Choose from:
        ///  - `already_paid` when the Invoice has already been paid. No payment
        ///    instructions will be printed on the Invoice.
        ///  - `pay_later` will print payment instructions on the Invoice.
        ///  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com).
        ///    Only for Jortt Plus users.
        ///
        ///The default is `pay_later`.
        pub payment_method: JorttV2InvoicingEntitiesInvoicePaymentMethod,
        ///A string reflecting the Peppol status of the invoice. Null if not
        /// sent via Peppol.
        pub peppol_status: ::std::string::String,
        ///Custom reference (for example an order ID)
        pub reference: ::std::string::String,
        ///Remarks printed on the Invoice (under the line items)
        pub remarks: ::std::string::String,
        ///How the Invoice should be sent
        pub send_method: JorttV2InvoicingEntitiesInvoiceSendMethod,
        ///The ID of the Tradename used for this Invoice. It should a resource
        /// identifier (UUID). If not set the default Organization will be used.
        pub tradename_id: ::std::string::String,
    }

    impl ::std::convert::From<&JorttV2InvoicingEntitiesInvoice> for JorttV2InvoicingEntitiesInvoice {
        fn from(value: &JorttV2InvoicingEntitiesInvoice) -> Self {
            value.clone()
        }
    }

    ///The status of an Invoice
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The status of an Invoice",
    ///  "examples": [
    ///    "draft"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "draft",
    ///    "sent"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum JorttV2InvoicingEntitiesInvoiceInvoiceStatus {
        #[serde(rename = "draft")]
        Draft,
        #[serde(rename = "sent")]
        Sent,
    }

    impl ::std::convert::From<&Self> for JorttV2InvoicingEntitiesInvoiceInvoiceStatus {
        fn from(value: &JorttV2InvoicingEntitiesInvoiceInvoiceStatus) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for JorttV2InvoicingEntitiesInvoiceInvoiceStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Draft => f.write_str("draft"),
                Self::Sent => f.write_str("sent"),
            }
        }
    }

    impl ::std::str::FromStr for JorttV2InvoicingEntitiesInvoiceInvoiceStatus {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "draft" => Ok(Self::Draft),
                "sent" => Ok(Self::Sent),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for JorttV2InvoicingEntitiesInvoiceInvoiceStatus {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String>
        for JorttV2InvoicingEntitiesInvoiceInvoiceStatus
    {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String>
        for JorttV2InvoicingEntitiesInvoiceInvoiceStatus
    {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///The language in which the Invoice will be translated
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The language in which the Invoice will be translated",
    ///  "examples": [
    ///    "nl"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "nl",
    ///    "de",
    ///    "en",
    ///    "fr",
    ///    "es"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum JorttV2InvoicingEntitiesInvoiceLanguage {
        #[serde(rename = "nl")]
        Nl,
        #[serde(rename = "de")]
        De,
        #[serde(rename = "en")]
        En,
        #[serde(rename = "fr")]
        Fr,
        #[serde(rename = "es")]
        Es,
    }

    impl ::std::convert::From<&Self> for JorttV2InvoicingEntitiesInvoiceLanguage {
        fn from(value: &JorttV2InvoicingEntitiesInvoiceLanguage) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for JorttV2InvoicingEntitiesInvoiceLanguage {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Nl => f.write_str("nl"),
                Self::De => f.write_str("de"),
                Self::En => f.write_str("en"),
                Self::Fr => f.write_str("fr"),
                Self::Es => f.write_str("es"),
            }
        }
    }

    impl ::std::str::FromStr for JorttV2InvoicingEntitiesInvoiceLanguage {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "nl" => Ok(Self::Nl),
                "de" => Ok(Self::De),
                "en" => Ok(Self::En),
                "fr" => Ok(Self::Fr),
                "es" => Ok(Self::Es),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for JorttV2InvoicingEntitiesInvoiceLanguage {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for JorttV2InvoicingEntitiesInvoiceLanguage {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for JorttV2InvoicingEntitiesInvoiceLanguage {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///`JorttV2InvoicingEntitiesInvoiceLineItemSuggestion`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "amount",
    ///    "description",
    ///    "ledger_account_id",
    ///    "quantity",
    ///    "vat"
    ///  ],
    ///  "properties": {
    ///    "amount": {
    ///      "$ref": "#/components/schemas/Jortt_V2_Shared_Entities_Amount"
    ///    },
    ///    "description": {
    ///      "description": "Description of the line item",
    ///      "examples": [
    ///        "this is a description example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "ledger_account_id": {
    ///      "description": "Resource identifier (UUID) of the Ledger Account
    /// for this line_item",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "quantity": {
    ///      "$ref": "#/components/schemas/Jortt_V2_Shared_Entities_Amount"
    ///    },
    ///    "vat": {
    ///      "$ref": "#/components/schemas/Jortt_V2_Shared_Entities_Vat"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV2InvoicingEntitiesInvoiceLineItemSuggestion {
        pub amount: JorttV2SharedEntitiesAmount,
        ///Description of the line item
        pub description: ::std::string::String,
        ///Resource identifier (UUID) of the Ledger Account for this line_item
        pub ledger_account_id: ::std::string::String,
        pub quantity: JorttV2SharedEntitiesAmount,
        pub vat: JorttV2SharedEntitiesVat,
    }

    impl ::std::convert::From<&JorttV2InvoicingEntitiesInvoiceLineItemSuggestion>
        for JorttV2InvoicingEntitiesInvoiceLineItemSuggestion
    {
        fn from(value: &JorttV2InvoicingEntitiesInvoiceLineItemSuggestion) -> Self {
            value.clone()
        }
    }

    ///How the Invoice can be paid. Determines the payment instructions printed
    /// on the Invoice. Choose from:
    ///  - `already_paid` when the Invoice has already been paid. No payment
    ///    instructions will be printed on the Invoice.
    ///  - `pay_later` will print payment instructions on the Invoice.
    ///  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com).
    ///    Only for Jortt Plus users.
    ///
    ///The default is `pay_later`.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "How the Invoice can be paid. Determines the payment instructions printed on the Invoice. Choose from:\n  - `already_paid` when the Invoice has already been paid. No payment instructions will be printed on the Invoice.\n  - `pay_later` will print payment instructions on the Invoice.\n  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com). Only for Jortt Plus users.\n\nThe default is `pay_later`.\n",
    ///  "examples": [
    ///    "pay_later"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "pay_later",
    ///    "direct_debit",
    ///    "already_paid"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum JorttV2InvoicingEntitiesInvoicePaymentMethod {
        #[serde(rename = "pay_later")]
        PayLater,
        #[serde(rename = "direct_debit")]
        DirectDebit,
        #[serde(rename = "already_paid")]
        AlreadyPaid,
    }

    impl ::std::convert::From<&Self> for JorttV2InvoicingEntitiesInvoicePaymentMethod {
        fn from(value: &JorttV2InvoicingEntitiesInvoicePaymentMethod) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for JorttV2InvoicingEntitiesInvoicePaymentMethod {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::PayLater => f.write_str("pay_later"),
                Self::DirectDebit => f.write_str("direct_debit"),
                Self::AlreadyPaid => f.write_str("already_paid"),
            }
        }
    }

    impl ::std::str::FromStr for JorttV2InvoicingEntitiesInvoicePaymentMethod {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "pay_later" => Ok(Self::PayLater),
                "direct_debit" => Ok(Self::DirectDebit),
                "already_paid" => Ok(Self::AlreadyPaid),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for JorttV2InvoicingEntitiesInvoicePaymentMethod {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String>
        for JorttV2InvoicingEntitiesInvoicePaymentMethod
    {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String>
        for JorttV2InvoicingEntitiesInvoicePaymentMethod
    {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///How the Invoice should be sent
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "How the Invoice should be sent",
    ///  "examples": [
    ///    "email"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "email",
    ///    "peppol",
    ///    "self"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum JorttV2InvoicingEntitiesInvoiceSendMethod {
        #[serde(rename = "email")]
        Email,
        #[serde(rename = "peppol")]
        Peppol,
        #[serde(rename = "self")]
        Self_,
    }

    impl ::std::convert::From<&Self> for JorttV2InvoicingEntitiesInvoiceSendMethod {
        fn from(value: &JorttV2InvoicingEntitiesInvoiceSendMethod) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for JorttV2InvoicingEntitiesInvoiceSendMethod {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Email => f.write_str("email"),
                Self::Peppol => f.write_str("peppol"),
                Self::Self_ => f.write_str("self"),
            }
        }
    }

    impl ::std::str::FromStr for JorttV2InvoicingEntitiesInvoiceSendMethod {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "email" => Ok(Self::Email),
                "peppol" => Ok(Self::Peppol),
                "self" => Ok(Self::Self_),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for JorttV2InvoicingEntitiesInvoiceSendMethod {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for JorttV2InvoicingEntitiesInvoiceSendMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for JorttV2InvoicingEntitiesInvoiceSendMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///`JorttV2InvoicingEntitiesLineItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "amount",
    ///    "description",
    ///    "ledger_account_id",
    ///    "quantity",
    ///    "total_amount_ex_vat",
    ///    "vat"
    ///  ],
    ///  "properties": {
    ///    "amount": {
    ///      "$ref": "#/components/schemas/Jortt_V2_Shared_Entities_Amount"
    ///    },
    ///    "description": {
    ///      "description": "Description of the line item",
    ///      "examples": [
    ///        "this is a description example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "ledger_account_id": {
    ///      "description": "Resource identifier (UUID) of the Ledger Account
    /// for this line_item",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "quantity": {
    ///      "$ref": "#/components/schemas/Jortt_V2_Shared_Entities_Amount"
    ///    },
    ///    "total_amount_ex_vat": {
    ///      "$ref": "#/components/schemas/Jortt_V2_Shared_Entities_Amount"
    ///    },
    ///    "vat": {
    ///      "$ref": "#/components/schemas/Jortt_V2_Shared_Entities_Vat"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV2InvoicingEntitiesLineItem {
        pub amount: JorttV2SharedEntitiesAmount,
        ///Description of the line item
        pub description: ::std::string::String,
        ///Resource identifier (UUID) of the Ledger Account for this line_item
        pub ledger_account_id: ::std::string::String,
        pub quantity: JorttV2SharedEntitiesAmount,
        pub total_amount_ex_vat: JorttV2SharedEntitiesAmount,
        pub vat: JorttV2SharedEntitiesVat,
    }

    impl ::std::convert::From<&JorttV2InvoicingEntitiesLineItem> for JorttV2InvoicingEntitiesLineItem {
        fn from(value: &JorttV2InvoicingEntitiesLineItem) -> Self {
            value.clone()
        }
    }

    ///`JorttV2InvoicingEntitiesVatPercentagesForCustomer`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "id",
    ///    "vats"
    ///  ],
    ///  "properties": {
    ///    "id": {
    ///      "description": "Resource identifier (UUID)",
    ///      "examples": [
    ///        "f8fd3e4e-da1c-43a7-892f-1410ac13e38a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "vats": {
    ///      "description": "list of valid vats",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref": "#/components/schemas/Jortt_V2_Shared_Entities_Vat"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV2InvoicingEntitiesVatPercentagesForCustomer {
        ///Resource identifier (UUID)
        pub id: ::std::string::String,
        ///list of valid vats
        pub vats: ::std::vec::Vec<JorttV2SharedEntitiesVat>,
    }

    impl ::std::convert::From<&JorttV2InvoicingEntitiesVatPercentagesForCustomer>
        for JorttV2InvoicingEntitiesVatPercentagesForCustomer
    {
        fn from(value: &JorttV2InvoicingEntitiesVatPercentagesForCustomer) -> Self {
            value.clone()
        }
    }

    ///Jortt_V2_Invoicing_Invoices_Responses_GetInvoiceLineItemSuggestionsResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description":
    /// "Jortt_V2_Invoicing_Invoices_Responses_GetInvoiceLineItemSuggestionsResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "description": "Response object containing a summary of line items
    /// for the given project",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref":
    /// "#/components/schemas/
    /// Jortt_V2_Invoicing_Entities_InvoiceLineItemSuggestion"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV2InvoicingInvoicesResponsesGetInvoiceLineItemSuggestionsResponse {
        ///Response object containing a summary of line items for the given
        /// project
        pub data: ::std::vec::Vec<JorttV2InvoicingEntitiesInvoiceLineItemSuggestion>,
    }

    impl
        ::std::convert::From<
            &JorttV2InvoicingInvoicesResponsesGetInvoiceLineItemSuggestionsResponse,
        > for JorttV2InvoicingInvoicesResponsesGetInvoiceLineItemSuggestionsResponse
    {
        fn from(
            value: &JorttV2InvoicingInvoicesResponsesGetInvoiceLineItemSuggestionsResponse,
        ) -> Self {
            value.clone()
        }
    }

    ///Jortt_V2_Invoicing_Invoices_Responses_GetInvoiceResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description":
    /// "Jortt_V2_Invoicing_Invoices_Responses_GetInvoiceResponse model",
    ///  "type": "object",
    ///  "required": [
    ///    "data",
    ///    "possible_actions"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "$ref": "#/components/schemas/Jortt_V2_Invoicing_Entities_Invoice"
    ///    },
    ///    "possible_actions": {
    ///      "description": "A list of strings indicating actions that can be
    /// taken with the associated invoice",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV2InvoicingInvoicesResponsesGetInvoiceResponse {
        pub data: JorttV2InvoicingEntitiesInvoice,
        ///A list of strings indicating actions that can be taken with the
        /// associated invoice
        pub possible_actions: ::std::vec::Vec<::std::string::String>,
    }

    impl ::std::convert::From<&JorttV2InvoicingInvoicesResponsesGetInvoiceResponse>
        for JorttV2InvoicingInvoicesResponsesGetInvoiceResponse
    {
        fn from(value: &JorttV2InvoicingInvoicesResponsesGetInvoiceResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V2_Invoicing_Invoices_Responses_GetPeppolSchemeCatalogResponse
    /// model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description":
    /// "Jortt_V2_Invoicing_Invoices_Responses_GetPeppolSchemeCatalogResponse
    /// model",
    ///  "type": "object",
    ///  "required": [
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "data": {
    ///      "description": "Response object containing a hash of peppol scheme
    /// options by country code",
    ///      "type": "object"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV2InvoicingInvoicesResponsesGetPeppolSchemeCatalogResponse {
        ///Response object containing a hash of peppol scheme options by
        /// country code
        pub data: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    }

    impl ::std::convert::From<&JorttV2InvoicingInvoicesResponsesGetPeppolSchemeCatalogResponse>
        for JorttV2InvoicingInvoicesResponsesGetPeppolSchemeCatalogResponse
    {
        fn from(value: &JorttV2InvoicingInvoicesResponsesGetPeppolSchemeCatalogResponse) -> Self {
            value.clone()
        }
    }

    ///Jortt_V2_Invoicing_Invoices_Responses_ListInvoicesResponse model
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description":
    /// "Jortt_V2_Invoicing_Invoices_Responses_ListInvoicesResponse model",
    ///  "type": "object",
    ///  "required": [
    ///    "_links",
    ///    "data"
    ///  ],
    ///  "properties": {
    ///    "_links": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Link"
    ///    },
    ///    "data": {
    ///      "description": "Response object containing a list of Invoices",
    ///      "type": "array",
    ///      "items": {
    ///        "$ref":
    /// "#/components/schemas/Jortt_V2_Invoicing_Entities_Invoice"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV2InvoicingInvoicesResponsesListInvoicesResponse {
        ///Response object containing a list of Invoices
        pub data: ::std::vec::Vec<JorttV2InvoicingEntitiesInvoice>,
        #[serde(rename = "_links")]
        pub links: JorttV1EntitiesLink,
    }

    impl ::std::convert::From<&JorttV2InvoicingInvoicesResponsesListInvoicesResponse>
        for JorttV2InvoicingInvoicesResponsesListInvoicesResponse
    {
        fn from(value: &JorttV2InvoicingInvoicesResponsesListInvoicesResponse) -> Self {
            value.clone()
        }
    }

    ///`JorttV2SharedEntitiesAmount`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "amount",
    ///    "currency"
    ///  ],
    ///  "properties": {
    ///    "amount": {
    ///      "type": "string"
    ///    },
    ///    "currency": {
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV2SharedEntitiesAmount {
        pub amount: ::std::string::String,
        pub currency: ::std::string::String,
    }

    impl ::std::convert::From<&JorttV2SharedEntitiesAmount> for JorttV2SharedEntitiesAmount {
        fn from(value: &JorttV2SharedEntitiesAmount) -> Self {
            value.clone()
        }
    }

    ///`JorttV2SharedEntitiesVat`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "category",
    ///    "value"
    ///  ],
    ///  "properties": {
    ///    "category": {
    ///      "description": "A string describing a vat category. Can be either
    /// exempt or nil",
    ///      "examples": [
    ///        "exempt"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "value": {
    ///      "description": "A string representing vat percentage as a decimal",
    ///      "examples": [
    ///        0.21
    ///      ],
    ///      "type": "number",
    ///      "format": "double"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct JorttV2SharedEntitiesVat {
        ///A string describing a vat category. Can be either exempt or nil
        pub category: ::std::string::String,
        pub value: f64,
    }

    impl ::std::convert::From<&JorttV2SharedEntitiesVat> for JorttV2SharedEntitiesVat {
        fn from(value: &JorttV2SharedEntitiesVat) -> Self {
            value.clone()
        }
    }

    ///`ListProjectLineItemsStatusFilter`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "billable",
    ///    "invoiced",
    ///    "concept",
    ///    "nonbillable"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum ListProjectLineItemsStatusFilter {
        #[serde(rename = "billable")]
        Billable,
        #[serde(rename = "invoiced")]
        Invoiced,
        #[serde(rename = "concept")]
        Concept,
        #[serde(rename = "nonbillable")]
        Nonbillable,
    }

    impl ::std::convert::From<&Self> for ListProjectLineItemsStatusFilter {
        fn from(value: &ListProjectLineItemsStatusFilter) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for ListProjectLineItemsStatusFilter {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Billable => f.write_str("billable"),
                Self::Invoiced => f.write_str("invoiced"),
                Self::Concept => f.write_str("concept"),
                Self::Nonbillable => f.write_str("nonbillable"),
            }
        }
    }

    impl ::std::str::FromStr for ListProjectLineItemsStatusFilter {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "billable" => Ok(Self::Billable),
                "invoiced" => Ok(Self::Invoiced),
                "concept" => Ok(Self::Concept),
                "nonbillable" => Ok(Self::Nonbillable),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ListProjectLineItemsStatusFilter {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ListProjectLineItemsStatusFilter {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ListProjectLineItemsStatusFilter {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///`ListProjectLineItemsV1StatusFilter`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "string",
    ///  "enum": [
    ///    "billable",
    ///    "invoiced",
    ///    "concept",
    ///    "nonbillable"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum ListProjectLineItemsV1StatusFilter {
        #[serde(rename = "billable")]
        Billable,
        #[serde(rename = "invoiced")]
        Invoiced,
        #[serde(rename = "concept")]
        Concept,
        #[serde(rename = "nonbillable")]
        Nonbillable,
    }

    impl ::std::convert::From<&Self> for ListProjectLineItemsV1StatusFilter {
        fn from(value: &ListProjectLineItemsV1StatusFilter) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for ListProjectLineItemsV1StatusFilter {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Billable => f.write_str("billable"),
                Self::Invoiced => f.write_str("invoiced"),
                Self::Concept => f.write_str("concept"),
                Self::Nonbillable => f.write_str("nonbillable"),
            }
        }
    }

    impl ::std::str::FromStr for ListProjectLineItemsV1StatusFilter {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "billable" => Ok(Self::Billable),
                "invoiced" => Ok(Self::Invoiced),
                "concept" => Ok(Self::Concept),
                "nonbillable" => Ok(Self::Nonbillable),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ListProjectLineItemsV1StatusFilter {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ListProjectLineItemsV1StatusFilter {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ListProjectLineItemsV1StatusFilter {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///Updates a Project Line item
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Updates a Project Line item",
    ///  "type": "object",
    ///  "properties": {
    ///    "amount": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "date": {
    ///      "description": "The date that the line item was logged on.",
    ///      "examples": [
    ///        "2020-02-23T00:00:00+01:00"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "description": {
    ///      "description": "A string describing line item.\n",
    ///      "examples": [
    ///        "Work done today"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "line_item_type": {
    ///      "description": "String representing the type of line item this is,
    /// can either be time_registration or cost.\n",
    ///      "examples": [
    ///        "time_registration"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "minutes": {
    ///      "description": "Minutes for this time registration. Only for time
    /// registrations",
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "quantity": {
    ///      "description": "Quantity for this time registration. Only for cost
    /// registrations",
    ///      "type": "object"
    ///    },
    ///    "status": {
    ///      "description": "String indicating the line item's billing status.
    /// Can be one of [billable, invoiced, concept, nonbillable]\n",
    ///      "examples": [
    ///        "billable"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "billable",
    ///        "invoiced",
    ///        "concept",
    ///        "nonbillable"
    ///      ]
    ///    },
    ///    "user_id": {
    ///      "description": "ID for the user associated with this line item.
    /// Uses token owner if not specified",
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct ProjectsIdLineItems {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub amount: ::std::option::Option<JorttV1EntitiesAmount>,
        ///The date that the line item was logged on.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub date: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        ///A string describing line item.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///String representing the type of line item this is, can either be
        /// time_registration or cost.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub line_item_type: ::std::option::Option<::std::string::String>,
        ///Minutes for this time registration. Only for time registrations
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub minutes: ::std::option::Option<i32>,
        ///Quantity for this time registration. Only for cost registrations
        #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
        pub quantity: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        ///String indicating the line item's billing status. Can be one of
        /// [billable, invoiced, concept, nonbillable]
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<ProjectsIdLineItemsStatus>,
        ///ID for the user associated with this line item. Uses token owner if
        /// not specified
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub user_id: ::std::option::Option<::std::string::String>,
    }

    impl ::std::convert::From<&ProjectsIdLineItems> for ProjectsIdLineItems {
        fn from(value: &ProjectsIdLineItems) -> Self {
            value.clone()
        }
    }

    impl ::std::default::Default for ProjectsIdLineItems {
        fn default() -> Self {
            Self {
                amount: Default::default(),
                date: Default::default(),
                description: Default::default(),
                line_item_type: Default::default(),
                minutes: Default::default(),
                quantity: Default::default(),
                status: Default::default(),
                user_id: Default::default(),
            }
        }
    }

    ///String indicating the line item's billing status. Can be one of
    /// [billable, invoiced, concept, nonbillable]
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "String indicating the line item's billing status. Can
    /// be one of [billable, invoiced, concept, nonbillable]\n",
    ///  "examples": [
    ///    "billable"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "billable",
    ///    "invoiced",
    ///    "concept",
    ///    "nonbillable"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum ProjectsIdLineItemsStatus {
        #[serde(rename = "billable")]
        Billable,
        #[serde(rename = "invoiced")]
        Invoiced,
        #[serde(rename = "concept")]
        Concept,
        #[serde(rename = "nonbillable")]
        Nonbillable,
    }

    impl ::std::convert::From<&Self> for ProjectsIdLineItemsStatus {
        fn from(value: &ProjectsIdLineItemsStatus) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for ProjectsIdLineItemsStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Billable => f.write_str("billable"),
                Self::Invoiced => f.write_str("invoiced"),
                Self::Concept => f.write_str("concept"),
                Self::Nonbillable => f.write_str("nonbillable"),
            }
        }
    }

    impl ::std::str::FromStr for ProjectsIdLineItemsStatus {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "billable" => Ok(Self::Billable),
                "invoiced" => Ok(Self::Invoiced),
                "concept" => Ok(Self::Concept),
                "nonbillable" => Ok(Self::Nonbillable),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for ProjectsIdLineItemsStatus {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for ProjectsIdLineItemsStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for ProjectsIdLineItemsStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///Sends an Invoice
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Sends an Invoice",
    ///  "type": "object",
    ///  "required": [
    ///    "send_method"
    ///  ],
    ///  "properties": {
    ///    "attachment_ids": {
    ///      "description": "The attachments to send with the email",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "attachment_mime_types": {
    ///      "description": "The MIME types of the attachments to send with the
    /// email",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "cc_addresses": {
    ///      "description": "Extra email addresses to CC when sending the
    /// invoice by email.",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "email_address_customer": {
    ///      "description": "The email address to send the invoice too. Required
    /// if sending by email.",
    ///      "type": "string"
    ///    },
    ///    "mail_body": {
    ///      "description": "Body of the email that will be sent with the
    /// invoice. Required if sending by email.",
    ///      "type": "string"
    ///    },
    ///    "mail_subject": {
    ///      "description": "Subject of the email that will be sent with the
    /// invoice. Required if sending by email.",
    ///      "type": "string"
    ///    },
    ///    "peppol_identifier": {
    ///      "description": "The Peppol identifier of the recipient. Required if
    /// sending by Peppol.",
    ///      "type": "string"
    ///    },
    ///    "peppol_scheme_code": {
    ///      "description": "The Code that described the given Peppol
    /// identifier. Required if sending by Peppol.",
    ///      "type": "string"
    ///    },
    ///    "send_copy_to_me": {
    ///      "description": "If true a copy of the invoice email will be sent to
    /// the users registered email.",
    ///      "type": "boolean"
    ///    },
    ///    "send_method": {
    ///      "description": "How the Invoice should be sent",
    ///      "examples": [
    ///        "email"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "email",
    ///        "peppol",
    ///        "self"
    ///      ]
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct SendInvoice {
        ///The attachments to send with the email
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub attachment_ids: ::std::vec::Vec<::std::string::String>,
        ///The MIME types of the attachments to send with the email
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub attachment_mime_types: ::std::vec::Vec<::std::string::String>,
        ///Extra email addresses to CC when sending the invoice by email.
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub cc_addresses: ::std::vec::Vec<::std::string::String>,
        ///The email address to send the invoice too. Required if sending by
        /// email.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub email_address_customer: ::std::option::Option<::std::string::String>,
        ///Body of the email that will be sent with the invoice. Required if
        /// sending by email.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub mail_body: ::std::option::Option<::std::string::String>,
        ///Subject of the email that will be sent with the invoice. Required if
        /// sending by email.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub mail_subject: ::std::option::Option<::std::string::String>,
        ///The Peppol identifier of the recipient. Required if sending by
        /// Peppol.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub peppol_identifier: ::std::option::Option<::std::string::String>,
        ///The Code that described the given Peppol identifier. Required if
        /// sending by Peppol.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub peppol_scheme_code: ::std::option::Option<::std::string::String>,
        ///If true a copy of the invoice email will be sent to the users
        /// registered email.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub send_copy_to_me: ::std::option::Option<bool>,
        ///How the Invoice should be sent
        pub send_method: SendInvoiceSendMethod,
    }

    impl ::std::convert::From<&SendInvoice> for SendInvoice {
        fn from(value: &SendInvoice) -> Self {
            value.clone()
        }
    }

    ///How the Invoice should be sent
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "How the Invoice should be sent",
    ///  "examples": [
    ///    "email"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "email",
    ///    "peppol",
    ///    "self"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum SendInvoiceSendMethod {
        #[serde(rename = "email")]
        Email,
        #[serde(rename = "peppol")]
        Peppol,
        #[serde(rename = "self")]
        Self_,
    }

    impl ::std::convert::From<&Self> for SendInvoiceSendMethod {
        fn from(value: &SendInvoiceSendMethod) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for SendInvoiceSendMethod {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Email => f.write_str("email"),
                Self::Peppol => f.write_str("peppol"),
                Self::Self_ => f.write_str("self"),
            }
        }
    }

    impl ::std::str::FromStr for SendInvoiceSendMethod {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "email" => Ok(Self::Email),
                "peppol" => Ok(Self::Peppol),
                "self" => Ok(Self::Self_),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for SendInvoiceSendMethod {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for SendInvoiceSendMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for SendInvoiceSendMethod {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///Sets the archived status for a customer
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Sets the archived status for a customer",
    ///  "type": "object",
    ///  "required": [
    ///    "archived"
    ///  ],
    ///  "properties": {
    ///    "archived": {
    ///      "description": "Whether or not the item has been archived.",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct SetCustomerArchived {
        ///Whether or not the item has been archived.
        pub archived: bool,
    }

    impl ::std::convert::From<&SetCustomerArchived> for SetCustomerArchived {
        fn from(value: &SetCustomerArchived) -> Self {
            value.clone()
        }
    }

    ///Sets the labels for a given invoice
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Sets the labels for a given invoice",
    ///  "type": "array",
    ///  "items": {
    ///    "type": "object",
    ///    "required": [
    ///      "label_ids"
    ///    ],
    ///    "properties": {
    ///      "label_ids": {
    ///        "description": "An array of label ids for
    /// example['e508ba44-f8a9-4aa9-b4e8-8d071a3454c4',
    /// 'c2ea9b6d-dc5f-4af0-b1ec-46daa4d7a37b']",
    ///        "type": "array",
    ///        "items": {
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct SetLabels(pub ::std::vec::Vec<SetLabelsItem>);
    impl ::std::ops::Deref for SetLabels {
        type Target = ::std::vec::Vec<SetLabelsItem>;
        fn deref(&self) -> &::std::vec::Vec<SetLabelsItem> {
            &self.0
        }
    }

    impl ::std::convert::From<SetLabels> for ::std::vec::Vec<SetLabelsItem> {
        fn from(value: SetLabels) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<&SetLabels> for SetLabels {
        fn from(value: &SetLabels) -> Self {
            value.clone()
        }
    }

    impl ::std::convert::From<::std::vec::Vec<SetLabelsItem>> for SetLabels {
        fn from(value: ::std::vec::Vec<SetLabelsItem>) -> Self {
            Self(value)
        }
    }

    ///`SetLabelsItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "label_ids"
    ///  ],
    ///  "properties": {
    ///    "label_ids": {
    ///      "description": "An array of label ids for
    /// example['e508ba44-f8a9-4aa9-b4e8-8d071a3454c4',
    /// 'c2ea9b6d-dc5f-4af0-b1ec-46daa4d7a37b']",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct SetLabelsItem {
        ///An array of label ids for
        /// example['e508ba44-f8a9-4aa9-b4e8-8d071a3454c4',
        /// 'c2ea9b6d-dc5f-4af0-b1ec-46daa4d7a37b']
        pub label_ids: ::std::vec::Vec<::std::string::String>,
    }

    impl ::std::convert::From<&SetLabelsItem> for SetLabelsItem {
        fn from(value: &SetLabelsItem) -> Self {
            value.clone()
        }
    }

    ///Updates a Customer
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Updates a Customer",
    ///  "type": "object",
    ///  "required": [
    ///    "customer_name",
    ///    "is_private"
    ///  ],
    ///  "properties": {
    ///    "additional_information": {
    ///      "description": "Extra Customer information",
    ///      "examples": [
    ///        "this is extra info"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_city": {
    ///      "description": "City of the address of a Customer (required when
    /// `is_private` is `false`)",
    ///      "examples": [
    ///        "Amsterdam"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_country_code": {
    ///      "description": "Country code of a Customer in [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2)\nformat (required when `is_private` is `false`, defaults to `NL`)\n",
    ///      "examples": [
    ///        "NL"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_extra_information": {
    ///      "description": "Extra line of Customer address information",
    ///      "examples": [
    ///        "2nd floor"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_postal_code": {
    ///      "description": "Postal code of the address of a Customer (required
    /// when `is_private` is `false`)",
    ///      "examples": [
    ///        "1012 AB"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "address_street": {
    ///      "description": "Street and house number of the address of a
    /// Customer (required when `is_private` is `false`)",
    ///      "examples": [
    ///        "Rozengracht 75a"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "attn": {
    ///      "description": "To the attention of",
    ///      "examples": [
    ///        "Finance Department"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "cc_emails": {
    ///      "description": "An array of e-mail addresses to CC when the Invoice
    /// is sent",
    ///      "examples": [
    ///        [
    ///          "example@email.com",
    ///          "example2@email.com"
    ///        ]
    ///      ],
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    },
    ///    "citizen_service_number": {
    ///      "description": "Citizen service number (BSN-nummer) of a Customer
    /// (applicable when `is_private` is `true`)",
    ///      "examples": [
    ///        "123456789"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "coc_number": {
    ///      "description": "The Chamber of Commerce number (KvK-nummer) of a
    /// Customer (applicable when `is_private` is `false`)",
    ///      "examples": [
    ///        "41202536"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "customer_name": {
    ///      "description": "Either a company name (when `is_private` is `false`) or a private person's full name (when `is_private` is `true`)",
    ///      "examples": [
    ///        "Jortt"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "date_of_birth": {
    ///      "description": "Date of birth of a Customer (applicable when
    /// `is_private` is `true`)",
    ///      "examples": [
    ///        "1985-04-29"
    ///      ],
    ///      "type": "string",
    ///      "format": "date"
    ///    },
    ///    "default_discount_description": {
    ///      "description": "Description a default discount to apply to any
    /// invoices or estimates created for this customer",
    ///      "examples": [
    ///        "this is a description example"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "default_discount_percentage": {
    ///      "description": "The default discount to apply expressed as a
    /// percentage",
    ///      "examples": [
    ///        21
    ///      ],
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "default_label_id": {
    ///      "description": "Resource identifier (UUID) of the label to be set
    /// as default for a customer, which will automatically be\napplied to their
    /// invoices & estimates.\n",
    ///      "examples": [
    ///        "57aab2d0-16b8-013d-3d2c-42742b204134"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "default_ledger_account_id": {
    ///      "description": "Resource identifier (UUID) of the ledger account to
    /// be set as default for a customer, which will\nautomatically be applied
    /// to their invoices.\n",
    ///      "examples": [
    ///        "61a5b600-16bc-013d-3d2d-42742b204134"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "email": {
    ///      "description": "E-mail address to send the Invoice to",
    ///      "examples": [
    ///        "example@email.com"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "email_salutation": {
    ///      "description": "Salutation used in the e-mail (template) when
    /// sending an Invoice",
    ///      "examples": [
    ///        "Geachte mevrouw,"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "first_name": {
    ///      "description": "First name of a Customer (applicable when
    /// `is_private` is `true`)",
    ///      "examples": [
    ///        "Jane"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "initials": {
    ///      "description": "Initials of a Customer (applicable when
    /// `is_private` is `true`)",
    ///      "examples": [
    ///        "FL"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "invoice_language": {
    ///      "description": "The language in which the Invoice will be
    /// translated",
    ///      "examples": [
    ///        "nl"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "nl",
    ///        "de",
    ///        "en",
    ///        "fr",
    ///        "es"
    ///      ]
    ///    },
    ///    "is_private": {
    ///      "description": "Whether this Customer is a private person (`true`)
    /// or a company (`false`)",
    ///      "examples": [
    ///        true
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "last_name": {
    ///      "description": "Last name of a Customer (applicable when
    /// `is_private` is `true`)",
    ///      "examples": [
    ///        "Doe"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "payment_method_invoice": {
    ///      "description": "How the Invoice can be paid. Determines the payment instructions printed on the Invoice. Choose from:\n  - `already_paid` when the Invoice has already been paid. No payment instructions will be printed on the Invoice.\n  - `pay_later` will print payment instructions on the Invoice.\n  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com). Only for Jortt Plus users.\n\nThe default is `pay_later`.\n",
    ///      "examples": [
    ///        "pay_later"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "pay_later",
    ///        "direct_debit",
    ///        "already_paid"
    ///      ]
    ///    },
    ///    "payment_term": {
    ///      "description": "Payment term for Invoices (in days, defaults to
    /// 30)",
    ///      "examples": [
    ///        30
    ///      ],
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "peppol_identifier": {
    ///      "description": "Code used to identify a Peppol legal entity. Used
    /// when sending invoices via Peppol",
    ///      "examples": [
    ///        12345677
    ///      ],
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "peppol_scheme_code": {
    ///      "description": "Prefix describing the scheme of the peppol
    /// identifier. Used when sending invoices via Peppol",
    ///      "type": "integer",
    ///      "format": "int64"
    ///    },
    ///    "phonenumber": {
    ///      "description": "A Customer's phone number",
    ///      "examples": [
    ///        "+31658798654"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "reference": {
    ///      "description": "Custom reference (for example the ID of a customer
    /// in an external CRM)",
    ///      "examples": [
    ///        "BX123-123"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "salutation": {
    ///      "description": "The way a Customer is addressed (applicable when
    /// `is_private` is `true`)",
    ///      "examples": [
    ///        "madam"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "sir",
    ///        "madam",
    ///        "family"
    ///      ]
    ///    },
    ///    "shift_vat": {
    ///      "description": "Whether or not to shift the VAT for a Customer
    /// (applicable when `is_private` is `false`)",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "vat_number": {
    ///      "description": "The VAT number (BTW-nummer) of a Customer (applicable when `is_private` is `false` and `shift_vat` is\n`true`)\n",
    ///      "examples": [
    ///        "NL000099998B57"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "website": {
    ///      "description": "A Customer's website",
    ///      "examples": [
    ///        "www.example.com"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct UpdateCustomer {
        ///Extra Customer information
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub additional_information: ::std::option::Option<::std::string::String>,
        ///City of the address of a Customer (required when `is_private` is
        /// `false`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub address_city: ::std::option::Option<::std::string::String>,
        ///Country code of a Customer in [ISO 3166-1 alpha-2](https://en.wikipedia.org/wiki/ISO_3166-1_alpha-2)
        ///format (required when `is_private` is `false`, defaults to `NL`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub address_country_code: ::std::option::Option<::std::string::String>,
        ///Extra line of Customer address information
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub address_extra_information: ::std::option::Option<::std::string::String>,
        ///Postal code of the address of a Customer (required when `is_private`
        /// is `false`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub address_postal_code: ::std::option::Option<::std::string::String>,
        ///Street and house number of the address of a Customer (required when
        /// `is_private` is `false`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub address_street: ::std::option::Option<::std::string::String>,
        ///To the attention of
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub attn: ::std::option::Option<::std::string::String>,
        ///An array of e-mail addresses to CC when the Invoice is sent
        #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
        pub cc_emails: ::std::vec::Vec<::std::string::String>,
        ///Citizen service number (BSN-nummer) of a Customer (applicable when
        /// `is_private` is `true`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub citizen_service_number: ::std::option::Option<::std::string::String>,
        ///The Chamber of Commerce number (KvK-nummer) of a Customer
        /// (applicable when `is_private` is `false`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub coc_number: ::std::option::Option<::std::string::String>,
        ///Either a company name (when `is_private` is `false`) or a private
        /// person's full name (when `is_private` is `true`)
        pub customer_name: ::std::string::String,
        ///Date of birth of a Customer (applicable when `is_private` is `true`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub date_of_birth: ::std::option::Option<::chrono::naive::NaiveDate>,
        ///Description a default discount to apply to any invoices or estimates
        /// created for this customer
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub default_discount_description: ::std::option::Option<::std::string::String>,
        ///The default discount to apply expressed as a percentage
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub default_discount_percentage: ::std::option::Option<i64>,
        ///Resource identifier (UUID) of the label to be set as default for a
        /// customer, which will automatically be applied to their
        /// invoices & estimates.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub default_label_id: ::std::option::Option<::std::string::String>,
        ///Resource identifier (UUID) of the ledger account to be set as
        /// default for a customer, which will automatically be applied
        /// to their invoices.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub default_ledger_account_id: ::std::option::Option<::std::string::String>,
        ///E-mail address to send the Invoice to
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub email: ::std::option::Option<::std::string::String>,
        ///Salutation used in the e-mail (template) when sending an Invoice
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub email_salutation: ::std::option::Option<::std::string::String>,
        ///First name of a Customer (applicable when `is_private` is `true`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub first_name: ::std::option::Option<::std::string::String>,
        ///Initials of a Customer (applicable when `is_private` is `true`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub initials: ::std::option::Option<::std::string::String>,
        ///The language in which the Invoice will be translated
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub invoice_language: ::std::option::Option<UpdateCustomerInvoiceLanguage>,
        ///Whether this Customer is a private person (`true`) or a company
        /// (`false`)
        pub is_private: bool,
        ///Last name of a Customer (applicable when `is_private` is `true`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub last_name: ::std::option::Option<::std::string::String>,
        ///How the Invoice can be paid. Determines the payment instructions
        /// printed on the Invoice. Choose from:
        ///  - `already_paid` when the Invoice has already been paid. No payment
        ///    instructions will be printed on the Invoice.
        ///  - `pay_later` will print payment instructions on the Invoice.
        ///  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com).
        ///    Only for Jortt Plus users.
        ///
        ///The default is `pay_later`.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub payment_method_invoice: ::std::option::Option<UpdateCustomerPaymentMethodInvoice>,
        ///Payment term for Invoices (in days, defaults to 30)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub payment_term: ::std::option::Option<i32>,
        ///Code used to identify a Peppol legal entity. Used when sending
        /// invoices via Peppol
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub peppol_identifier: ::std::option::Option<i64>,
        ///Prefix describing the scheme of the peppol identifier. Used when
        /// sending invoices via Peppol
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub peppol_scheme_code: ::std::option::Option<i64>,
        ///A Customer's phone number
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub phonenumber: ::std::option::Option<::std::string::String>,
        ///Custom reference (for example the ID of a customer in an external
        /// CRM)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reference: ::std::option::Option<::std::string::String>,
        ///The way a Customer is addressed (applicable when `is_private` is
        /// `true`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub salutation: ::std::option::Option<UpdateCustomerSalutation>,
        ///Whether or not to shift the VAT for a Customer (applicable when
        /// `is_private` is `false`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub shift_vat: ::std::option::Option<bool>,
        ///The VAT number (BTW-nummer) of a Customer (applicable when
        /// `is_private` is `false` and `shift_vat` is `true`)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub vat_number: ::std::option::Option<::std::string::String>,
        ///A Customer's website
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub website: ::std::option::Option<::std::string::String>,
    }

    impl ::std::convert::From<&UpdateCustomer> for UpdateCustomer {
        fn from(value: &UpdateCustomer) -> Self {
            value.clone()
        }
    }

    ///The language in which the Invoice will be translated
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The language in which the Invoice will be translated",
    ///  "examples": [
    ///    "nl"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "nl",
    ///    "de",
    ///    "en",
    ///    "fr",
    ///    "es"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum UpdateCustomerInvoiceLanguage {
        #[serde(rename = "nl")]
        Nl,
        #[serde(rename = "de")]
        De,
        #[serde(rename = "en")]
        En,
        #[serde(rename = "fr")]
        Fr,
        #[serde(rename = "es")]
        Es,
    }

    impl ::std::convert::From<&Self> for UpdateCustomerInvoiceLanguage {
        fn from(value: &UpdateCustomerInvoiceLanguage) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for UpdateCustomerInvoiceLanguage {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Nl => f.write_str("nl"),
                Self::De => f.write_str("de"),
                Self::En => f.write_str("en"),
                Self::Fr => f.write_str("fr"),
                Self::Es => f.write_str("es"),
            }
        }
    }

    impl ::std::str::FromStr for UpdateCustomerInvoiceLanguage {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "nl" => Ok(Self::Nl),
                "de" => Ok(Self::De),
                "en" => Ok(Self::En),
                "fr" => Ok(Self::Fr),
                "es" => Ok(Self::Es),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for UpdateCustomerInvoiceLanguage {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for UpdateCustomerInvoiceLanguage {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for UpdateCustomerInvoiceLanguage {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///How the Invoice can be paid. Determines the payment instructions printed
    /// on the Invoice. Choose from:
    ///  - `already_paid` when the Invoice has already been paid. No payment
    ///    instructions will be printed on the Invoice.
    ///  - `pay_later` will print payment instructions on the Invoice.
    ///  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com).
    ///    Only for Jortt Plus users.
    ///
    ///The default is `pay_later`.
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "How the Invoice can be paid. Determines the payment instructions printed on the Invoice. Choose from:\n  - `already_paid` when the Invoice has already been paid. No payment instructions will be printed on the Invoice.\n  - `pay_later` will print payment instructions on the Invoice.\n  - `direct_debit` requires a connection with [Mollie](https://www.mollie.com). Only for Jortt Plus users.\n\nThe default is `pay_later`.\n",
    ///  "examples": [
    ///    "pay_later"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "pay_later",
    ///    "direct_debit",
    ///    "already_paid"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum UpdateCustomerPaymentMethodInvoice {
        #[serde(rename = "pay_later")]
        PayLater,
        #[serde(rename = "direct_debit")]
        DirectDebit,
        #[serde(rename = "already_paid")]
        AlreadyPaid,
    }

    impl ::std::convert::From<&Self> for UpdateCustomerPaymentMethodInvoice {
        fn from(value: &UpdateCustomerPaymentMethodInvoice) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for UpdateCustomerPaymentMethodInvoice {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::PayLater => f.write_str("pay_later"),
                Self::DirectDebit => f.write_str("direct_debit"),
                Self::AlreadyPaid => f.write_str("already_paid"),
            }
        }
    }

    impl ::std::str::FromStr for UpdateCustomerPaymentMethodInvoice {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "pay_later" => Ok(Self::PayLater),
                "direct_debit" => Ok(Self::DirectDebit),
                "already_paid" => Ok(Self::AlreadyPaid),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for UpdateCustomerPaymentMethodInvoice {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for UpdateCustomerPaymentMethodInvoice {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for UpdateCustomerPaymentMethodInvoice {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///The way a Customer is addressed (applicable when `is_private` is `true`)
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "The way a Customer is addressed (applicable when
    /// `is_private` is `true`)",
    ///  "examples": [
    ///    "madam"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "sir",
    ///    "madam",
    ///    "family"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum UpdateCustomerSalutation {
        #[serde(rename = "sir")]
        Sir,
        #[serde(rename = "madam")]
        Madam,
        #[serde(rename = "family")]
        Family,
    }

    impl ::std::convert::From<&Self> for UpdateCustomerSalutation {
        fn from(value: &UpdateCustomerSalutation) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for UpdateCustomerSalutation {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Sir => f.write_str("sir"),
                Self::Madam => f.write_str("madam"),
                Self::Family => f.write_str("family"),
            }
        }
    }

    impl ::std::str::FromStr for UpdateCustomerSalutation {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "sir" => Ok(Self::Sir),
                "madam" => Ok(Self::Madam),
                "family" => Ok(Self::Family),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for UpdateCustomerSalutation {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for UpdateCustomerSalutation {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for UpdateCustomerSalutation {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    ///Update a Loonjournaalpost
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Update a Loonjournaalpost",
    ///  "type": "object",
    ///  "properties": {
    ///    "afdrachtvermindering_speur_en_ontwikkelingswerk": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "bruto_loon": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "declaraties_algemeen": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "declaraties_auto_en_transportkosten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "declaraties_kantoorkosten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "declaraties_lunch_en_diner_representatiekosten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "declaraties_reiskosten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "declaraties_verkoopkosten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "eindheffing_wkr": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "netto_inhoudingen": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "onbelaste_reiskostenvergoedingen": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "onbelaste_vergoedingen_gericht_vrijgesteld": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "onbelaste_vergoedingen_wkr": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "reservering_eindejaarsuitkering": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "reservering_vakantiegeld": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "te_betalen_eindejaarsuitkering": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "te_betalen_loonbeslag": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "te_betalen_nettolonen": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "te_betalen_pensioenpremies": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "te_betalen_sociale_lasten_loonbelasting": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "te_betalen_vakantiegeld": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "werkgeversdeel_pensioenkosten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "werkgeversdeel_sociale_lasten": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct UpdateLoonjournaalpost {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub afdrachtvermindering_speur_en_ontwikkelingswerk:
            ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub bruto_loon: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub declaraties_algemeen: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub declaraties_auto_en_transportkosten: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub declaraties_kantoorkosten: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub declaraties_lunch_en_diner_representatiekosten:
            ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub declaraties_reiskosten: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub declaraties_verkoopkosten: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub eindheffing_wkr: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub netto_inhoudingen: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub onbelaste_reiskostenvergoedingen: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub onbelaste_vergoedingen_gericht_vrijgesteld:
            ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub onbelaste_vergoedingen_wkr: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reservering_eindejaarsuitkering: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reservering_vakantiegeld: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub te_betalen_eindejaarsuitkering: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub te_betalen_loonbeslag: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub te_betalen_nettolonen: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub te_betalen_pensioenpremies: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub te_betalen_sociale_lasten_loonbelasting: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub te_betalen_vakantiegeld: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub werkgeversdeel_pensioenkosten: ::std::option::Option<JorttV1EntitiesAmount>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub werkgeversdeel_sociale_lasten: ::std::option::Option<JorttV1EntitiesAmount>,
    }

    impl ::std::convert::From<&UpdateLoonjournaalpost> for UpdateLoonjournaalpost {
        fn from(value: &UpdateLoonjournaalpost) -> Self {
            value.clone()
        }
    }

    impl ::std::default::Default for UpdateLoonjournaalpost {
        fn default() -> Self {
            Self {
                afdrachtvermindering_speur_en_ontwikkelingswerk: Default::default(),
                bruto_loon: Default::default(),
                declaraties_algemeen: Default::default(),
                declaraties_auto_en_transportkosten: Default::default(),
                declaraties_kantoorkosten: Default::default(),
                declaraties_lunch_en_diner_representatiekosten: Default::default(),
                declaraties_reiskosten: Default::default(),
                declaraties_verkoopkosten: Default::default(),
                eindheffing_wkr: Default::default(),
                netto_inhoudingen: Default::default(),
                onbelaste_reiskostenvergoedingen: Default::default(),
                onbelaste_vergoedingen_gericht_vrijgesteld: Default::default(),
                onbelaste_vergoedingen_wkr: Default::default(),
                reservering_eindejaarsuitkering: Default::default(),
                reservering_vakantiegeld: Default::default(),
                te_betalen_eindejaarsuitkering: Default::default(),
                te_betalen_loonbeslag: Default::default(),
                te_betalen_nettolonen: Default::default(),
                te_betalen_pensioenpremies: Default::default(),
                te_betalen_sociale_lasten_loonbelasting: Default::default(),
                te_betalen_vakantiegeld: Default::default(),
                werkgeversdeel_pensioenkosten: Default::default(),
                werkgeversdeel_sociale_lasten: Default::default(),
            }
        }
    }

    ///Updates a Project
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Updates a Project",
    ///  "type": "object",
    ///  "properties": {
    ///    "customer_id": {
    ///      "description": "Resource identifier (UUID) for the project
    /// customer. Required if `is_internal` is false.\n",
    ///      "examples": [
    ///        "500fda8f-2c95-46b7-983b-f12df4f75b21"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "default_hourly_rate": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "default_registration_description": {
    ///      "description": "A string that can be used to prefill project
    /// registrations.\n",
    ///      "examples": [
    ///        "This project is fun"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "description": {
    ///      "description": "A string describing the project.\n",
    ///      "examples": [
    ///        "This project is fun"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "is_internal": {
    ///      "description": "Whether or not the project is an internal project.
    /// Internal projects are not attributed to customer.\n",
    ///      "examples": [
    ///        false
    ///      ],
    ///      "type": "boolean"
    ///    },
    ///    "name": {
    ///      "description": "The name of the project.\n",
    ///      "examples": [
    ///        "Jortt Logo Design"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "reference": {
    ///      "description": "Custom reference (for example an order ID)",
    ///      "examples": [
    ///        "123"
    ///      ],
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct UpdateProject {
        ///Resource identifier (UUID) for the project customer. Required if
        /// `is_internal` is false.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub customer_id: ::std::option::Option<::std::string::String>,
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub default_hourly_rate: ::std::option::Option<JorttV1EntitiesAmount>,
        ///A string that can be used to prefill project registrations.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub default_registration_description: ::std::option::Option<::std::string::String>,
        ///A string describing the project.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///Whether or not the project is an internal project. Internal projects
        /// are not attributed to customer.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub is_internal: ::std::option::Option<bool>,
        ///The name of the project.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub name: ::std::option::Option<::std::string::String>,
        ///Custom reference (for example an order ID)
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub reference: ::std::option::Option<::std::string::String>,
    }

    impl ::std::convert::From<&UpdateProject> for UpdateProject {
        fn from(value: &UpdateProject) -> Self {
            value.clone()
        }
    }

    impl ::std::default::Default for UpdateProject {
        fn default() -> Self {
            Self {
                customer_id: Default::default(),
                default_hourly_rate: Default::default(),
                default_registration_description: Default::default(),
                description: Default::default(),
                is_internal: Default::default(),
                name: Default::default(),
                reference: Default::default(),
            }
        }
    }

    ///Upload images to jortt
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Upload images to jortt",
    ///  "type": "array",
    ///  "items": {
    ///    "type": "object",
    ///    "required": [
    ///      "images"
    ///    ],
    ///    "properties": {
    ///      "images": {
    ///        "description": "An array of base64 encoded images",
    ///        "type": "array",
    ///        "items": {
    ///          "type": "string"
    ///        }
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    #[serde(transparent)]
    pub struct UploadReceipt(pub ::std::vec::Vec<UploadReceiptItem>);
    impl ::std::ops::Deref for UploadReceipt {
        type Target = ::std::vec::Vec<UploadReceiptItem>;
        fn deref(&self) -> &::std::vec::Vec<UploadReceiptItem> {
            &self.0
        }
    }

    impl ::std::convert::From<UploadReceipt> for ::std::vec::Vec<UploadReceiptItem> {
        fn from(value: UploadReceipt) -> Self {
            value.0
        }
    }

    impl ::std::convert::From<&UploadReceipt> for UploadReceipt {
        fn from(value: &UploadReceipt) -> Self {
            value.clone()
        }
    }

    impl ::std::convert::From<::std::vec::Vec<UploadReceiptItem>> for UploadReceipt {
        fn from(value: ::std::vec::Vec<UploadReceiptItem>) -> Self {
            Self(value)
        }
    }

    ///`UploadReceiptItem`
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "type": "object",
    ///  "required": [
    ///    "images"
    ///  ],
    ///  "properties": {
    ///    "images": {
    ///      "description": "An array of base64 encoded images",
    ///      "type": "array",
    ///      "items": {
    ///        "type": "string"
    ///      }
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct UploadReceiptItem {
        ///An array of base64 encoded images
        pub images: ::std::vec::Vec<::std::string::String>,
    }

    impl ::std::convert::From<&UploadReceiptItem> for UploadReceiptItem {
        fn from(value: &UploadReceiptItem) -> Self {
            value.clone()
        }
    }

    ///Updates a Project Line item
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "Updates a Project Line item",
    ///  "type": "object",
    ///  "properties": {
    ///    "amount": {
    ///      "$ref": "#/components/schemas/Jortt_V1_Entities_Amount"
    ///    },
    ///    "date": {
    ///      "description": "The date that the line item was logged on.",
    ///      "examples": [
    ///        "2020-02-23T00:00:00+01:00"
    ///      ],
    ///      "type": "string",
    ///      "format": "date-time"
    ///    },
    ///    "description": {
    ///      "description": "A string describing line item.\n",
    ///      "examples": [
    ///        "Work done today"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "line_item_type": {
    ///      "description": "String representing the type of line item this is,
    /// can either be time_registration or cost.\n",
    ///      "examples": [
    ///        "time_registration"
    ///      ],
    ///      "type": "string"
    ///    },
    ///    "minutes": {
    ///      "description": "Minutes for this time registration. Only for time
    /// registrations",
    ///      "type": "integer",
    ///      "format": "int32"
    ///    },
    ///    "quantity": {
    ///      "description": "Quantity for this time registration. Only for cost
    /// registrations",
    ///      "type": "object"
    ///    },
    ///    "status": {
    ///      "description": "String indicating the line item's billing status.
    /// Can be one of [billable, invoiced, concept, nonbillable]\n",
    ///      "examples": [
    ///        "billable"
    ///      ],
    ///      "type": "string",
    ///      "enum": [
    ///        "billable",
    ///        "invoiced",
    ///        "concept",
    ///        "nonbillable"
    ///      ]
    ///    },
    ///    "user_id": {
    ///      "description": "ID for the user associated with this line item.
    /// Uses token owner if not specified",
    ///      "type": "string"
    ///    }
    ///  }
    ///}
    /// ```
    /// </details>
    #[derive(:: serde :: Deserialize, :: serde :: Serialize, Clone, Debug)]
    pub struct V1ProjectsIdLineItems {
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub amount: ::std::option::Option<JorttV1EntitiesAmount>,
        ///The date that the line item was logged on.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub date: ::std::option::Option<::chrono::DateTime<::chrono::offset::Utc>>,
        ///A string describing line item.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub description: ::std::option::Option<::std::string::String>,
        ///String representing the type of line item this is, can either be
        /// time_registration or cost.
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub line_item_type: ::std::option::Option<::std::string::String>,
        ///Minutes for this time registration. Only for time registrations
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub minutes: ::std::option::Option<i32>,
        ///Quantity for this time registration. Only for cost registrations
        #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
        pub quantity: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
        ///String indicating the line item's billing status. Can be one of
        /// [billable, invoiced, concept, nonbillable]
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub status: ::std::option::Option<V1ProjectsIdLineItemsStatus>,
        ///ID for the user associated with this line item. Uses token owner if
        /// not specified
        #[serde(default, skip_serializing_if = "::std::option::Option::is_none")]
        pub user_id: ::std::option::Option<::std::string::String>,
    }

    impl ::std::convert::From<&V1ProjectsIdLineItems> for V1ProjectsIdLineItems {
        fn from(value: &V1ProjectsIdLineItems) -> Self {
            value.clone()
        }
    }

    impl ::std::default::Default for V1ProjectsIdLineItems {
        fn default() -> Self {
            Self {
                amount: Default::default(),
                date: Default::default(),
                description: Default::default(),
                line_item_type: Default::default(),
                minutes: Default::default(),
                quantity: Default::default(),
                status: Default::default(),
                user_id: Default::default(),
            }
        }
    }

    ///String indicating the line item's billing status. Can be one of
    /// [billable, invoiced, concept, nonbillable]
    ///
    /// <details><summary>JSON schema</summary>
    ///
    /// ```json
    ///{
    ///  "description": "String indicating the line item's billing status. Can
    /// be one of [billable, invoiced, concept, nonbillable]\n",
    ///  "examples": [
    ///    "billable"
    ///  ],
    ///  "type": "string",
    ///  "enum": [
    ///    "billable",
    ///    "invoiced",
    ///    "concept",
    ///    "nonbillable"
    ///  ]
    ///}
    /// ```
    /// </details>
    #[derive(
        :: serde :: Deserialize,
        :: serde :: Serialize,
        Clone,
        Copy,
        Debug,
        Eq,
        Hash,
        Ord,
        PartialEq,
        PartialOrd,
    )]
    pub enum V1ProjectsIdLineItemsStatus {
        #[serde(rename = "billable")]
        Billable,
        #[serde(rename = "invoiced")]
        Invoiced,
        #[serde(rename = "concept")]
        Concept,
        #[serde(rename = "nonbillable")]
        Nonbillable,
    }

    impl ::std::convert::From<&Self> for V1ProjectsIdLineItemsStatus {
        fn from(value: &V1ProjectsIdLineItemsStatus) -> Self {
            value.clone()
        }
    }

    impl ::std::fmt::Display for V1ProjectsIdLineItemsStatus {
        fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
            match *self {
                Self::Billable => f.write_str("billable"),
                Self::Invoiced => f.write_str("invoiced"),
                Self::Concept => f.write_str("concept"),
                Self::Nonbillable => f.write_str("nonbillable"),
            }
        }
    }

    impl ::std::str::FromStr for V1ProjectsIdLineItemsStatus {
        type Err = self::error::ConversionError;
        fn from_str(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            match value {
                "billable" => Ok(Self::Billable),
                "invoiced" => Ok(Self::Invoiced),
                "concept" => Ok(Self::Concept),
                "nonbillable" => Ok(Self::Nonbillable),
                _ => Err("invalid value".into()),
            }
        }
    }

    impl ::std::convert::TryFrom<&str> for V1ProjectsIdLineItemsStatus {
        type Error = self::error::ConversionError;
        fn try_from(value: &str) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<&::std::string::String> for V1ProjectsIdLineItemsStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: &::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }

    impl ::std::convert::TryFrom<::std::string::String> for V1ProjectsIdLineItemsStatus {
        type Error = self::error::ConversionError;
        fn try_from(
            value: ::std::string::String,
        ) -> ::std::result::Result<Self, self::error::ConversionError> {
            value.parse()
        }
    }
}

#[derive(Clone, Debug)]
///Client for Jortt API
///
///# Introduction
///
///Welcome to the Jortt API. This API is meant for applications that want to
/// connect to the [Jortt](https://www.jortt.nl) application.
///
///This API is designed around the [REST principles](https://en.wikipedia.org/wiki/Representational_state_transfer).
///
///[OAuth 2.0](https://oauth.net/2) is used for authentication and authorization.
///
///The Jortt API supports [Open API](https://en.wikipedia.org/wiki/OpenAPI_Specification) version 2.0 (formerly known as
///Swagger) for describing the API interface. Check [openapi.tools](https://openapi.tools) for handy tooling (such a
///generating client libraries).
///
///You can also [download the API specification](https://api.jortt.nl/swagger_doc).
///
///## Test with Postman app
///
///The **Run in Postman** button imports and opens the Jortt collection of API
/// endpoints directly in your Postman app. Ready to create your first customer
/// and invoice via the API.
///
///[![Run in Postman](https://run.pstmn.io/button.svg)](https://app.getpostman.com/run-collection/9338c4f4e3adefafa561)
///
///To get an Access token, **edit** the Jortt API collection, go to the
/// **Authorization** tab and use the **Get New Access Token** button.
///
///# Connecting
///
///Connecting your application with the Jortt API requires you to register your
/// application as a client in our authorization server. We support the
/// following <a href="https://oauth.net/2/grant-types/" target="_blank">OAuth 2.0 grant types</a>:
///
/// - [Authorization code](#authorization-code-grant-type) (for third party
///   apps, for example a webshop)
/// - [Client credentials](#client-credentials-grant-type) (for your own app)
///
///After successful registration you will receive the necessary credentials
/// (client ID and secret) to initiate the OAuth 2.0 flow to gain access.
///
///When retrieving the initial `access_token` you need to pass the `client_id`
/// and `client_secret` in the `Authorization` header.
///
///## Authorization code grant type
///
///The `authorization_code` grant type should be used by third party
/// applications (for example a webshop) that can be used by any Jortt
/// administration. If you are developing an application just for your own
/// administration, you must use the [client credentials](#
/// client-credentials-grant-type) grant type.
///
///The following links describe the `authorization_code` grant type in detail:
///
/// - [OAuth.net](https://oauth.net/2/grant-types/authorization-code/)
/// - [Article from Digital Ocean](https://www.digitalocean.com/community/tutorials/an-introduction-to-oauth-2#grant-type-authorization-code)
/// - [Official RFC](https://tools.ietf.org/html/rfc6749#section-4.1)
///
///For the `authorization_code` grant type, you don't necessarily need access
/// to a Jortt account (although it may be handy for testing). You can always <a href="https://app.jortt.nl/van-start" target="_blank">sign up for a free Jortt account</a>.
///
///In order to use the `authorization_code` grant type, please send an e-mail
/// to <a href="mailto:support@jortt.nl">support@jortt.nl</a> to register your
/// application and provide the following information:
///
/// - Application name
/// - Redirect URL
/// - Required [scopes](#scopes)
///
///### Getting a Jortt adminstration's (read: user's) consent
///
///Your application first needs to decide which permissions it is requesting,
/// then send the user to a browser to get their permission. To begin the
/// authorization flow, the application constructs a URL like the following and
/// open a browser to that URL.
///
///<aside class="notice">
///The 'response_type' HTTP param must have value 'code'.
///</aside>
///
///<aside class="notice">
///The 'redirect_uri' HTTP param must be one that was specified when
/// registering your application. </aside>
///
///<aside class="notice">
///The 'scope' HTTP param can only contain (either the same or less) scopes
/// that were specified when registering your application. Define multiple
/// scopes separated by a space, for example: 'invoices:read invoices:write'.
/// </aside>
///
///<aside class="notice">
///The 'state' HTTP param should be used to protect against CSRF attacks.
///</aside>
///
///
///```bash
/// curl https://app.jortt.nl/oauth-provider/oauth/authorize?client_id=YOUR_CLIENT_ID&redirect_uri=YOUR_REDIRECT_URI&response_type=code&scope=YOUR_SCOPES&state=RANDOM_STRING
/// ```
///
///When the user visits this URL, it will present them with a prompt asking if
/// they would like to authorize your application's request.
///
///<img src="https://app.jortt.nl/img/api-authorization.png" width="25%"/>
///
///If the user approves the request, Jortt will redirect the browser back to
/// the `redirect_uri` specified by your application, adding a `code` to the
/// query string along with the provided `state` parameter.
///
///<aside class="notice">
///It is highly recommended to use a generated random string for the `state`
/// parameter. By checking this parameter on the redirect back to your
/// application you'll prevent any possible CSRF attacks. You should discard any
/// response that does not contain a mathing `state` parameter
///</aside>
///
///<aside class="notice">
///The authorization code is only valid for 10 minutes.
///</aside>
///
///### Obtaining an access token
///
///<aside class="notice">
///The Client ID & secret must be passed via Basic Authentication.
///</aside>
///
///<aside class="notice">
///The 'grant_type' HTTP param must have value 'authorization_code'.
///</aside>
///
///<aside class="notice">
///The 'redirect_uri' HTTP param must have the same value as specified when
/// requesting user consent. </aside>
///
///For example:
///
///```bash
/// curl -X POST -u "YOUR_CLIENT_ID:YOUR_CLIENT_SECRET" -d "grant_type=authorization_code&code=YOUR_AUTHORIZATION_CODE&redirect_uri=YOUR_REDIRECT_URI" https://app.jortt.nl/oauth-provider/oauth/token
/// ```
///
///Would respond with:
///
///```json
/// {
///  "access_token": "YOUR_ACCESS_TOKEN",
///  "token_type": "Bearer",
///  "expires_in": 7200,
///  "refresh_token": "YOUR_REFRESH_TOKEN",
///  "scope": "YOUR_SCOPES",
///  "created_at": 1587717832
/// }
/// ```
///
///### Refreshing a token
///
///<aside class="notice">
///The Client ID & secret must be passed via Basic Authentication.
///</aside>
///
///<aside class="notice">
///The 'grant_type' HTTP param must have value 'refresh_token'.
///</aside>
///
///For example:
///
///```bash
/// curl -X POST -u "YOUR_CLIENT_ID:YOUR_CLIENT_SECRET" -d "grant_type=refresh_token&refresh_token=YOUR_REFRESH_TOKEN" https://app.jortt.nl/oauth-provider/oauth/token
/// ```
///
///Would respond with:
///
///```json
/// {
///  "access_token": "YOUR_NEW_ACCESS_TOKEN",
///  "token_type": "Bearer",
///  "expires_in": 7200,
///  "refresh_token": "YOUR_NEW_REFRESH_TOKEN",
///  "scope": "YOUR_SCOPES",
///  "created_at": 1587717832
/// }
/// ```
///
///## Client credentials grant type
///
///The `client_credentials` grant type should be used by applications that
/// you've built solely for your own administration (the application is bound to
/// the administration that created it). If you are developing an application
/// that should be accessible for all Jortt administrations (for example a
/// webshop), you must use the [authorization
/// code](#authorization-code-grant-type) grant type.
///
///The following links describe the `client_credentials` grant type in detail:
///
/// - [OAuth.net](https://oauth.net/2/grant-types/client-credentials/)
/// - [Article from Digital Ocean](https://www.digitalocean.com/community/tutorials/an-introduction-to-oauth-2#grant-type-client-credentials)
/// - [Official RFC](https://tools.ietf.org/html/rfc6749#section-4.4)
///
///You will need to have access to a <a href="https://app.jortt.nl/van-start" target="_blank">Jortt account</a>, and
///<a href="https://app.jortt.nl/new_profile/api/jortt/oauth_applications/list" target="_blank">register your application</a>.
///
///### Obtaining an access token
///
///<aside class="notice">
///The Client ID & secret must be passed via Basic Authentication.
///</aside>
///
///<aside class="notice">
///The 'grant_type' HTTP param must have value 'client_credentials'.
///</aside>
///
///<aside class="notice">
///The 'scope' HTTP param can only contain (either the same or less) scopes
/// that were specified when registering your application. Define multiple
/// scopes separated by a space, for example: 'invoices:read invoices:write'.
/// </aside>
///
///For example:
///
///```bash
/// curl -X POST -u "YOUR_CLIENT_ID:YOUR_CLIENT_SECRET" -d "grant_type=client_credentials&scope=YOUR_SCOPES" https://app.jortt.nl/oauth-provider/oauth/token
/// ```
///
///Would respond with:
///
///```json
/// {
///  "access_token": "YOUR_ACCESS_TOKEN",
///  "token_type": "Bearer",
///  "expires_in": 7200,
///  "scope": "YOUR_SCOPES",
///  "created_at": 1588331418
/// }
/// ```
///
///# Making requests
///
///Whenever you make an HTTP request to the Jortt API, the response will
/// contain a [JSON](https://json.org/) object with (at least) either a `data` key (a success response) or
///an `error` key (an error response).
///
///Please check the documentation of endpoints for the details of responses.
///
///The `access_token` must be provided as an HTTP header: `Authorization:
/// Bearer YOUR_ACCESS_TOKEN`.
///
///## Success response
///
///An HTTP response with status code `200 OK` or `201 Created` indicates the
/// request was successful.
///
///### Request example
///
///```bash
/// curl -X GET https://api.jortt.nl/customers/c4075eb6-2028-457e-817f-a6a8d4703fbb -H "Authorization: Bearer czZCaGRSa3F0MzpnWDFmQmF0M2JW"
/// ```
///
///### Response example
///
///```http
/// HTTP/1.1 200 OK
/// Content-Type: application/json
///
/// {
///  "data": [
///    {
///      "id": "c4075eb6-2028-457e-817f-a6a8d4703fbb",
///      ... more properties
///    }
///  ]
/// }
/// ```
///
///## Error response
///
///An HTTP response with status code `4xx` or `5xx` indicates there was an
/// error while processing the request. The response body will contain extra
/// information about the [error](#tocSerror).
///
///### Request example
///
///```bash
/// curl -X POST https://api.jortt.nl/customers -H "Authorization: Bearer czZCaGRSa3F0MzpnWDFmQmF0M2JW"
/// ```
///
///### Response example
///
///```http
/// HTTP/1.1 422 Unprocessable Entity
/// Content-Type: application/json
///
/// {
///  "error": {
///    "code": 422,
///    "key": "invalid_params",
///    "message": "The parameters are invalid (either missing, not of the correct type or incorrect format).",
///    "details": [
///      {
///        "param": "customer_id",
///        "key": "is_missing",
///        "message": "is missing"
///      }
///    ]
///  }
/// }
/// ```
///
///## Errors
///
///The following table describes the [errors](#tocSerror) found in responses.
///
///| Code  | Key                                | Description                                                                                                                                 |
///| ----- | ---------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
///| `401` | `access_token.invalid` | The `access_token` is either missing or invalid. |
///| `401` | `access_token.expired` | The `access_token` has expired. Use `refresh_token` to get a new `access_token`. |
///| `401` | `access_token.revoked` | The `access_token` has been revoked. |
///| `401` | `scopes.insufficient` | Insufficient permissions (read: missing scopes) to access resource. Your [application](#connecting) probably needs more [scopes](#scopes). |
///| `401` | `organization.non_existing` | The corresponding organization for your access token does not exist. |
///| `401` | `organization.requires_mkb_plan` | The corresponding organization for your access token does not have a Jortt MKB or Jortt Plus plan. |
///| `401` | `user.non_existing` | The corresponding user for your access token does not exist. |
///| `401` | `user.invalid_credentials` | The corresponding user for your credentials does not exist. |
///| `401` | `two_factor_code.invalid` | Invalid code supplied. |
///| `401` | `two_factor_code.missing_secret` | Two-step verification code |
///| `404` | `endpoint.not_found` | Invalid or non existing endpoint. |
///| `404` | `resource.not_found` | Requested resource cannot be found. |
///| `405` | `resource.method_not_allowed` | The method is not allowed on this resource. |
///| `409` | `resource.conflict` | A conflict occurred while processing the request. This can happen when two processes are trying to modify the same resource simultaneously. |
///| `422` | `params.invalid` | The parameters are invalid (either missing, not of the correct type or incorrect format). |
///| `422` | `params.invalid_format` | The parameters could not be parsed (as specified by the Content-Type header). Please either specify the correct Content-Type or fix the parameters formatting. |
///| `422` | `params.invalid_encoding` | The parameters contain invalid UTF-8 characters and could not be parsed. |
///| `422` | `operation.invalid` | The operation could not be executed on the resource. |
///| `429` | `request.throttled` | The request has been throttled, please try again later. |
///| `500` | `server.internal_error` | Internal server error. Sorry, we screwed up :-( Please try again later. |
///| `503` | `server.maintenance` | API is temporarily offline for maintenance. Please try again later. |
///| `503` | `integration.outage` | An integration has an outage. Please try again later. |
///
///
///# Rate limiting
///In order to ensure fair performance of our API we have rate limits in place.
/// This limit is set to `10` requests per second.
///
///# Pagination
///Fetching all objects of a resource can be convenient. At the same time,
/// returning too many objects at once can be unpractical from a performance
/// perspective.
///
///Doing so might be too much work for the Jortt API to generate, or for your
/// system to process.
///
///For this reason in the case of a request that should return a list of
/// objects, the Jortt API only returns a subset of the requested set of
/// objects. In other words, the Jortt API chops the result of a certain API
/// method call into pages you are able to programmatically scroll through.
///
///The maximum number of objects returned per page is 100.
///
///In those cases, a successful response body will contain a `data` key and a
/// `_links` key with extra information to be able to paginate.
/// [links](#tocSlink)
///
///For example:
///
///```bash
/// curl -X GET https://api.jortt.nl/customers?query=bob -H "Authorization: Bearer czZCaGRSa3F0MzpnWDFmQmF0M2JW"
/// ```
///
///Would respond with:
///
///```http
/// HTTP/1.1 200 OK
/// Content-Type: application/json
///
/// {
///  "data": [
///    {
///      "id": "c4075eb6-2028-457e-817f-a6a8d4703fbb",
///      ... more properties
///    }
///    {
///      "id": "d453034d-6a33-44b3-8d5f-f962beeeb956",
///      ... more properties
///    }
///    ... more objects
///  ]
///  "_links": {
///      "self": {
///        "href": "https://api.jortt.nl/customers?query=bob?page=1",
///        "type": "application/json"
///      },
///      "previous": null,
///      "next": {
///        "href": "https://api.jortt.nl/customers?query=bob?page=2",
///        "type": "application/json"
///      },
///      "documentation": {
///        "href": "https://developer.jortt.nl/#pagination",
///        "type": "application/json"
///      },
///  }
/// }
/// ```
///
///
///https://www.jortt.nl/over-ons/AlgemeneVoorwaardenJortt.pdf
///
///Version: 1.0.0
pub struct Client {
    pub(crate) baseurl: String,
    pub(crate) client: reqwest::Client,
}

impl Client {
    /// Create a new client.
    ///
    /// `baseurl` is the base URL provided to the internal
    /// `reqwest::Client`, and should include a scheme and hostname,
    /// as well as port and a path stem if applicable.
    pub fn new(baseurl: &str) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let client = {
            let dur = ::std::time::Duration::from_secs(15u64);
            reqwest::ClientBuilder::new()
                .connect_timeout(dur)
                .timeout(dur)
        };
        #[cfg(target_arch = "wasm32")]
        let client = reqwest::ClientBuilder::new();
        Self::new_with_client(baseurl, client.build().unwrap())
    }

    /// Construct a new client with an existing `reqwest::Client`,
    /// allowing more control over its configuration.
    ///
    /// `baseurl` is the base URL provided to the internal
    /// `reqwest::Client`, and should include a scheme and hostname,
    /// as well as port and a path stem if applicable.
    pub fn new_with_client(baseurl: &str, client: reqwest::Client) -> Self {
        Self {
            baseurl: baseurl.to_string(),
            client,
        }
    }
}

impl ClientInfo<()> for Client {
    fn api_version() -> &'static str {
        "1.0.0"
    }

    fn baseurl(&self) -> &str {
        self.baseurl.as_str()
    }

    fn client(&self) -> &reqwest::Client {
        &self.client
    }

    fn inner(&self) -> &() {
        &()
    }
}

impl ClientHooks<()> for &Client {}
#[allow(clippy::all)]
impl Client {
    ///Returns valid peppol scheme options by country code
    ///
    ///Sends a `GET` request to `/v2/invoices/peppol-scheme-catalog`
    pub async fn get_peppol_scheme_catalog<'a>(
        &'a self,
    ) -> Result<
        ResponseValue<types::JorttV2InvoicingInvoicesResponsesGetPeppolSchemeCatalogResponse>,
        Error<()>,
    > {
        let url = format!("{}/v2/invoices/peppol-scheme-catalog", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_peppol_scheme_catalog",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of Invoices
    ///
    ///If the `query` is null (e.g `GET /invoices`), it will retrieve all
    /// Invoices ordered by `created_at`. Otherwise if a `query` is passed
    /// (e.g `GET /invoices?query=foo`), it will search and list only the
    /// Invoices matching the query, ordered by `created_at`.
    ///If the `invoice_status` is null (e.g `GET /invoices`), it will retrieve
    /// all Invoices ordered by `created_at`. Otherwise if a
    /// `invoice_status` is passed (e.g `GET /invoices?invoice_status=draft`),
    /// it will search and list only the Invoices matching the
    /// invoice_status with status draft, ordered by `created_at`.
    ///
    ///
    ///Sends a `GET` request to `/v2/invoices`
    ///
    ///Arguments:
    /// - `invoice_status`: invoice_status  options [sent draft unpaid late
    ///   paid]
    /// - `page`: Page of the response (minimum 1)
    /// - `query`: Search query (at least 3 characters)
    pub async fn list_invoices_v2<'a>(
        &'a self,
        invoice_status: Option<&'a str>,
        page: Option<i32>,
        query: Option<&'a str>,
    ) -> Result<
        ResponseValue<types::JorttV2InvoicingInvoicesResponsesListInvoicesResponse>,
        Error<()>,
    > {
        let url = format!("{}/v2/invoices", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .query(&progenitor_client::QueryParam::new(
                "invoice_status",
                &invoice_status,
            ))
            .query(&progenitor_client::QueryParam::new("page", &page))
            .query(&progenitor_client::QueryParam::new("query", &query))
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "list_invoices_v2",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Creates (and optionally sends) an Invoice V2
    ///
    ///When the optional `send_method` is not provided, the Invoice will be
    /// created as a Draft.
    ///
    ///When the optional `send_method` parameter is provided, the Invoice will
    /// also be scheduled for sending.
    ///
    ///By polling the [`GET /invoices/{id}`](#get-invoice-by-id) endpoint you
    /// can check if the Invoice has been sent (the returned Invoice's
    /// `invoice_status` attribute is then set to `sent` otherwise it will
    /// be `draft`).
    ///
    ///
    ///Sends a `POST` request to `/v2/invoices`
    pub async fn create_and_optionally_send_an_invoice_v2<'a>(
        &'a self,
        body: &'a types::CreateInvoiceV2,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesResourceCreatedResponse>, Error<()>>
    {
        let url = format!("{}/v2/invoices", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "create_and_optionally_send_an_invoice_v2",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns an Invoice by ID
    ///
    ///Sends a `GET` request to `/v2/invoices/{id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    pub async fn get_invoice_by_id_v2<'a>(
        &'a self,
        id: &'a str,
    ) -> Result<ResponseValue<types::JorttV2InvoicingInvoicesResponsesGetInvoiceResponse>, Error<()>>
    {
        let url = format!(
            "{}/v2/invoices/{}",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_invoice_by_id_v2",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Edits an Invoice V2
    ///
    ///Edits an invoice, provided said invoice has not been finalized.
    ///NOTE: You may receive unexpected errors if any data on the invoice is
    /// invalid. When correcting invalid data only the relevant fields
    /// should be filled.
    ///
    ///
    ///Sends a `PUT` request to `/v2/invoices/{id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    /// - `body`
    pub async fn edit_invoice_v2<'a>(
        &'a self,
        id: &'a str,
        body: &'a types::EditInvoiceV2,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/v2/invoices/{}",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .put(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "edit_invoice_v2",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of suggested line items
    ///
    ///Returns a list of suggested line items for a given invoice based on the
    /// given query. The invoice must have an associated customer or 404 is
    /// returned.
    ///
    ///
    ///Sends a `GET` request to `/v2/invoices/{id}/line_item_suggestions`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    /// - `query`: Query string to search for suggestions with
    pub async fn get_line_item_suggestions_v2<'a>(
        &'a self,
        id: &'a str,
        query: &'a str,
    ) -> Result<
        ResponseValue<
            types::JorttV2InvoicingInvoicesResponsesGetInvoiceLineItemSuggestionsResponse,
        >,
        Error<()>,
    > {
        let url = format!(
            "{}/v2/invoices/{}/line_item_suggestions",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .query(&progenitor_client::QueryParam::new("query", &query))
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_line_item_suggestions_v2",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns an Invoice by ID
    ///
    ///Sends a `GET` request to `/v1/invoices/{id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    pub async fn get_invoice_by_id_v1<'a>(
        &'a self,
        id: &'a str,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesGetInvoiceResponse>, Error<()>> {
        let url = format!(
            "{}/v1/invoices/{}",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_invoice_by_id_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Edits an Invoice
    ///
    ///Edits an invoice, provided said invoice has not been finalized.
    ///NOTE: This operation will overwrite existing invoice data for all
    /// fields, fields that are not supplied will be nulled.
    ///
    ///
    ///Sends a `PUT` request to `/v1/invoices/{id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    /// - `body`
    pub async fn edit_invoice_v1<'a>(
        &'a self,
        id: &'a str,
        body: &'a types::EditInvoice,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/v1/invoices/{}",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .put(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "edit_invoice_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Deletes an Invoice by ID
    ///
    ///Sends a `DELETE` request to `/v1/invoices/{id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    pub async fn delete_invoice_by_id_v1<'a>(
        &'a self,
        id: &'a str,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/v1/invoices/{}",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self.client.delete(url).headers(header_map).build()?;
        let info = OperationInfo {
            operation_id: "delete_invoice_by_id_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Sets the labels for a given invoice
    ///
    ///Sets the labels for a given invoice
    ///
    ///
    ///Sends a `PUT` request to `/v1/invoices/{id}/set_labels`
    pub async fn set_invoice_labels_v1<'a>(
        &'a self,
        id: i32,
        body: &'a types::SetLabels,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/v1/invoices/{}/set_labels",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .put(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "set_invoice_labels_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Creates (and optionally sends) a credit Invoice
    ///
    ///When the optional `send_method` is not provided, the Invoice will be
    /// created as a Draft.
    ///
    ///When the optional `send_method` parameter is provided, the Invoice will
    /// also be scheduled for sending.
    ///
    ///By polling the [`GET /invoices/{id}`](#get-invoice-by-id) endpoint you
    /// can check if the Invoice  been sent (the returned Invoice's
    /// `invoice_status` attribute is then set to `sent` otherwise it will be
    /// `draft`).
    ///
    ///
    ///Sends a `POST` request to `/v1/invoices/{id}/credit`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) of the invoice you want to credit
    /// - `body`
    pub async fn creates_and_optionally_sends_a_credit_invoice_v1<'a>(
        &'a self,
        id: &'a str,
        body: &'a types::CreateCreditInvoice,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesResourceCreatedResponse>, Error<()>>
    {
        let url = format!(
            "{}/v1/invoices/{}/credit",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "creates_and_optionally_sends_a_credit_invoice_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of Invoices
    ///
    ///
    ///If the `query` is null (e.g `GET /invoices`), it will retrieve all
    /// Invoices ordered by `created_at`.
    ///
    ///Otherwise if a `query` is passed (e.g `GET /invoices?query=foo`), it
    /// will search and list only the Invoices matching the query, ordered
    /// by `created_at`.
    ///
    ///
    ///If the `invoice_status` is null (e.g `GET /invoices`), it will retrieve
    /// all Invoices ordered by `created_at`.
    ///
    ///Otherwise if a `invoice_status` is passed (e.g `GET
    /// /invoices?invoice_status=draft`), it will search and list only the
    /// Invoices matching the invoice_status with status draft, ordered by
    /// `created_at`.
    ///
    ///
    ///Sends a `GET` request to `/v1/invoices`
    ///
    ///Arguments:
    /// - `invoice_status`: invoice_status  options [sent draft unpaid late
    ///   paid]
    /// - `page`: Page of the response (minimum 1)
    /// - `query`: Search query (at least 3 characters)
    pub async fn list_invoices_v1<'a>(
        &'a self,
        invoice_status: Option<&'a str>,
        page: Option<i32>,
        query: Option<&'a str>,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesListInvoicesResponse>, Error<()>> {
        let url = format!("{}/v1/invoices", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .query(&progenitor_client::QueryParam::new(
                "invoice_status",
                &invoice_status,
            ))
            .query(&progenitor_client::QueryParam::new("page", &page))
            .query(&progenitor_client::QueryParam::new("query", &query))
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "list_invoices_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Creates (and optionally sends) an Invoice
    ///
    ///When the optional `send_method` is not provided, the Invoice will be
    /// created as a Draft.
    ///
    ///When the optional `send_method` parameter is provided, the Invoice will
    /// also be scheduled for sending.
    ///
    ///By polling the [`GET /invoices/{id}`](#get-invoice-by-id) endpoint you
    /// can check if the Invoice has been sent (the returned Invoice's
    /// `invoice_status` attribute is then set to `sent` otherwise it will
    /// be `draft`).
    ///
    ///
    ///Sends a `POST` request to `/v1/invoices`
    pub async fn create_and_optionally_send_an_invoice_v1<'a>(
        &'a self,
        body: &'a types::CreateInvoice,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesResourceCreatedResponse>, Error<()>>
    {
        let url = format!("{}/v1/invoices", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "create_and_optionally_send_an_invoice_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a URL from which the invoice PDF can be downloaded
    ///
    ///Only returns a URL for sent invoices. Will fail otherwise.
    ///
    ///Note: The returned URL expires after 10 minutes.
    ///
    ///
    ///Sends a `GET` request to `/v1/invoices/{id}/download`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    pub async fn download_invoice_pdf_v1<'a>(
        &'a self,
        id: &'a str,
    ) -> Result<ResponseValue<ByteStream>, Error<()>> {
        let url = format!(
            "{}/v1/invoices/{}/download",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self.client.get(url).headers(header_map).build()?;
        let info = OperationInfo {
            operation_id: "download_invoice_pdf_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => Ok(ResponseValue::stream(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns the next possible invoice number
    ///
    ///Sends a `GET` request to
    /// `/v1/invoices/{id}/next_possible_invoice_number`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    pub async fn get_next_possible_invoice_number_v1<'a>(
        &'a self,
        id: &'a str,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesNextPossibleInvoiceNumberResponse>,
        Error<()>,
    > {
        let url = format!(
            "{}/v1/invoices/{}/next_possible_invoice_number",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_next_possible_invoice_number_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of suggested line items
    ///
    ///Returns a list of suggested line items for a given invoice based on the
    /// given query. The invoice must have an associated customer or 404 is
    /// returned.
    ///
    ///
    ///Sends a `GET` request to `/v1/invoices/{id}/line_item_suggestions`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    /// - `query`: Query string to search for suggestions with
    pub async fn get_line_item_suggestions_v1<'a>(
        &'a self,
        id: &'a str,
        query: &'a str,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesGetInvoiceLineItemSuggestionsResponse>,
        Error<()>,
    > {
        let url = format!(
            "{}/v1/invoices/{}/line_item_suggestions",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .query(&progenitor_client::QueryParam::new("query", &query))
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_line_item_suggestions_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Sends an Invoice
    ///
    ///                  Sends an invoice by the method indicated in the params.
    ///If email is selected additional parameters must be provided as
    /// indicated.
    ///
    ///
    ///Sends a `POST` request to `/v1/invoices/{id}/send`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    /// - `body`
    pub async fn send_invoice_v1<'a>(
        &'a self,
        id: &'a str,
        body: &'a types::SendInvoice,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/v1/invoices/{}/send",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "send_invoice_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns the current send settings for the invoice
    ///
    ///Sends a `GET` request to `/v1/invoices/{id}/send_settings`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    pub async fn get_send_settings_v1<'a>(
        &'a self,
        id: &'a str,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesSendSettingsInvoiceResponse>, Error<()>>
    {
        let url = format!(
            "{}/v1/invoices/{}/send_settings",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_send_settings_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Copies an Invoice
    ///
    ///Creates an unsent copy of a sent invoice.
    ///
    ///
    ///Sends a `POST` request to `/v1/invoices/{id}/copy`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    pub async fn copy_an_invoice_v1<'a>(
        &'a self,
        id: &'a str,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesResourceCreatedResponse>, Error<()>>
    {
        let url = format!(
            "{}/v1/invoices/{}/copy",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "copy_an_invoice_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns an Invoice by ID
    ///
    ///Sends a `GET` request to `/invoices/{id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    pub async fn get_invoice_by_id<'a>(
        &'a self,
        id: &'a str,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesGetInvoiceResponse>, Error<()>> {
        let url = format!("{}/invoices/{}", self.baseurl, encode_path(&id.to_string()),);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_invoice_by_id",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Edits an Invoice
    ///
    ///Edits an invoice, provided said invoice has not been finalized.
    ///NOTE: This operation will overwrite existing invoice data for all
    /// fields, fields that are not supplied will be nulled.
    ///
    ///
    ///Sends a `PUT` request to `/invoices/{id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    /// - `body`
    pub async fn edit_invoice<'a>(
        &'a self,
        id: &'a str,
        body: &'a types::EditInvoice,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!("{}/invoices/{}", self.baseurl, encode_path(&id.to_string()),);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .put(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "edit_invoice",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Deletes an Invoice by ID
    ///
    ///Sends a `DELETE` request to `/invoices/{id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    pub async fn delete_invoice_by_id<'a>(
        &'a self,
        id: &'a str,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!("{}/invoices/{}", self.baseurl, encode_path(&id.to_string()),);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self.client.delete(url).headers(header_map).build()?;
        let info = OperationInfo {
            operation_id: "delete_invoice_by_id",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Sets the labels for a given invoice
    ///
    ///Sets the labels for a given invoice
    ///
    ///
    ///Sends a `PUT` request to `/invoices/{id}/set_labels`
    pub async fn set_invoice_labels<'a>(
        &'a self,
        id: i32,
        body: &'a types::SetLabels,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/invoices/{}/set_labels",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .put(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "set_invoice_labels",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Creates (and optionally sends) a credit Invoice
    ///
    ///When the optional `send_method` is not provided, the Invoice will be
    /// created as a Draft.
    ///
    ///When the optional `send_method` parameter is provided, the Invoice will
    /// also be scheduled for sending.
    ///
    ///By polling the [`GET /invoices/{id}`](#get-invoice-by-id) endpoint you
    /// can check if the Invoice  been sent (the returned Invoice's
    /// `invoice_status` attribute is then set to `sent` otherwise it will be
    /// `draft`).
    ///
    ///
    ///Sends a `POST` request to `/invoices/{id}/credit`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) of the invoice you want to credit
    /// - `body`
    pub async fn creates_and_optionally_sends_a_credit_invoice<'a>(
        &'a self,
        id: &'a str,
        body: &'a types::CreateCreditInvoice,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesResourceCreatedResponse>, Error<()>>
    {
        let url = format!(
            "{}/invoices/{}/credit",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "creates_and_optionally_sends_a_credit_invoice",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of Invoices
    ///
    ///
    ///If the `query` is null (e.g `GET /invoices`), it will retrieve all
    /// Invoices ordered by `created_at`.
    ///
    ///Otherwise if a `query` is passed (e.g `GET /invoices?query=foo`), it
    /// will search and list only the Invoices matching the query, ordered
    /// by `created_at`.
    ///
    ///
    ///If the `invoice_status` is null (e.g `GET /invoices`), it will retrieve
    /// all Invoices ordered by `created_at`.
    ///
    ///Otherwise if a `invoice_status` is passed (e.g `GET
    /// /invoices?invoice_status=draft`), it will search and list only the
    /// Invoices matching the invoice_status with status draft, ordered by
    /// `created_at`.
    ///
    ///
    ///Sends a `GET` request to `/invoices`
    ///
    ///Arguments:
    /// - `invoice_status`: invoice_status  options [sent draft unpaid late
    ///   paid]
    /// - `page`: Page of the response (minimum 1)
    /// - `query`: Search query (at least 3 characters)
    pub async fn list_invoices<'a>(
        &'a self,
        invoice_status: Option<&'a str>,
        page: Option<i32>,
        query: Option<&'a str>,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesListInvoicesResponse>, Error<()>> {
        let url = format!("{}/invoices", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .query(&progenitor_client::QueryParam::new(
                "invoice_status",
                &invoice_status,
            ))
            .query(&progenitor_client::QueryParam::new("page", &page))
            .query(&progenitor_client::QueryParam::new("query", &query))
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "list_invoices",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Creates (and optionally sends) an Invoice
    ///
    ///When the optional `send_method` is not provided, the Invoice will be
    /// created as a Draft.
    ///
    ///When the optional `send_method` parameter is provided, the Invoice will
    /// also be scheduled for sending.
    ///
    ///By polling the [`GET /invoices/{id}`](#get-invoice-by-id) endpoint you
    /// can check if the Invoice has been sent (the returned Invoice's
    /// `invoice_status` attribute is then set to `sent` otherwise it will
    /// be `draft`).
    ///
    ///
    ///Sends a `POST` request to `/invoices`
    pub async fn create_and_optionally_send_an_invoice<'a>(
        &'a self,
        body: &'a types::CreateInvoice,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesResourceCreatedResponse>, Error<()>>
    {
        let url = format!("{}/invoices", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "create_and_optionally_send_an_invoice",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a URL from which the invoice PDF can be downloaded
    ///
    ///Only returns a URL for sent invoices. Will fail otherwise.
    ///
    ///Note: The returned URL expires after 10 minutes.
    ///
    ///
    ///Sends a `GET` request to `/invoices/{id}/download`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    pub async fn download_invoice_pdf<'a>(
        &'a self,
        id: &'a str,
    ) -> Result<ResponseValue<ByteStream>, Error<()>> {
        let url = format!(
            "{}/invoices/{}/download",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self.client.get(url).headers(header_map).build()?;
        let info = OperationInfo {
            operation_id: "download_invoice_pdf",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => Ok(ResponseValue::stream(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns the next possible invoice number
    ///
    ///Sends a `GET` request to `/invoices/{id}/next_possible_invoice_number`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    pub async fn get_next_possible_invoice_number<'a>(
        &'a self,
        id: &'a str,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesNextPossibleInvoiceNumberResponse>,
        Error<()>,
    > {
        let url = format!(
            "{}/invoices/{}/next_possible_invoice_number",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_next_possible_invoice_number",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of suggested line items
    ///
    ///Returns a list of suggested line items for a given invoice based on the
    /// given query. The invoice must have an associated customer or 404 is
    /// returned.
    ///
    ///
    ///Sends a `GET` request to `/invoices/{id}/line_item_suggestions`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    /// - `query`: Query string to search for suggestions with
    pub async fn get_line_item_suggestions<'a>(
        &'a self,
        id: &'a str,
        query: &'a str,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesGetInvoiceLineItemSuggestionsResponse>,
        Error<()>,
    > {
        let url = format!(
            "{}/invoices/{}/line_item_suggestions",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .query(&progenitor_client::QueryParam::new("query", &query))
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_line_item_suggestions",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Sends an Invoice
    ///
    ///                  Sends an invoice by the method indicated in the params.
    ///If email is selected additional parameters must be provided as
    /// indicated.
    ///
    ///
    ///Sends a `POST` request to `/invoices/{id}/send`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    /// - `body`
    pub async fn send_invoice<'a>(
        &'a self,
        id: &'a str,
        body: &'a types::SendInvoice,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/invoices/{}/send",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "send_invoice",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns the current send settings for the invoice
    ///
    ///Sends a `GET` request to `/invoices/{id}/send_settings`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    pub async fn get_send_settings<'a>(
        &'a self,
        id: &'a str,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesSendSettingsInvoiceResponse>, Error<()>>
    {
        let url = format!(
            "{}/invoices/{}/send_settings",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_send_settings",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Copies an Invoice
    ///
    ///Creates an unsent copy of a sent invoice.
    ///
    ///
    ///Sends a `POST` request to `/invoices/{id}/copy`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    pub async fn copy_an_invoice<'a>(
        &'a self,
        id: &'a str,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesResourceCreatedResponse>, Error<()>>
    {
        let url = format!(
            "{}/invoices/{}/copy",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "copy_an_invoice",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns vats that are valid on today's date for a Customer by ID
    ///
    ///Sends a `GET` request to `/v2/customers/{customer_id}/vat-percentages`
    ///
    ///Arguments:
    /// - `customer_id`: Resource identifier (UUID)
    pub async fn get_vat_percentages_for_a_customer_by_id_v2<'a>(
        &'a self,
        customer_id: &'a str,
    ) -> Result<
        ResponseValue<
            types::JorttV2InvoicingCustomersResponsesGetVatPercentagesForCustomerResponse,
        >,
        Error<()>,
    > {
        let url = format!(
            "{}/v2/customers/{}/vat-percentages",
            self.baseurl,
            encode_path(&customer_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_vat_percentages_for_a_customer_by_id_v2",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of Customers
    ///
    ///A Customer can be either a private person or a company.
    ///
    ///If the `query` is null (e.g `GET /customers`), it will retrieve all
    /// Customers in alphabetical order of `customer_name`.
    ///
    ///Otherwise if a `query` is passed (e.g `GET /customers?query=foo`), it
    /// will search and list only the Customers matching the query, ordered
    /// alphabetically on `customer_name``.
    ///
    ///
    ///Sends a `GET` request to `/v1/customers`
    ///
    ///Arguments:
    /// - `page`: Page of the response (minimum 1)
    /// - `query`: Search query (at least 3 characters)
    pub async fn list_customers_v1<'a>(
        &'a self,
        page: Option<i32>,
        query: Option<&'a str>,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesListCustomersResponse>, Error<()>>
    {
        let url = format!("{}/v1/customers", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .query(&progenitor_client::QueryParam::new("page", &page))
            .query(&progenitor_client::QueryParam::new("query", &query))
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "list_customers_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Creates a Customer
    ///
    ///A Customer can either be a private person (set `is_private` to `true`)
    /// or a company (set `is_private` to `false`).
    ///
    ///The required attributes are different for a private person than a
    /// company. See parameters documentation below for details.
    ///
    ///
    ///Sends a `POST` request to `/v1/customers`
    pub async fn create_customer_v1<'a>(
        &'a self,
        body: &'a types::CreateCustomer,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesResourceCreatedResponse>, Error<()>>
    {
        let url = format!("{}/v1/customers", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "create_customer_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a Customer by ID
    ///
    ///Sends a `GET` request to `/v1/customers/{customer_id}`
    ///
    ///Arguments:
    /// - `customer_id`: Resource identifier (UUID)
    pub async fn get_customer_by_id_v1<'a>(
        &'a self,
        customer_id: &'a str,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesGetCustomerResponse>, Error<()>> {
        let url = format!(
            "{}/v1/customers/{}",
            self.baseurl,
            encode_path(&customer_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_customer_by_id_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Updates a Customer
    ///
    ///A Customer can either be a private person (set `is_private` to `true`)
    /// or a company (set `is_private` to `false`).
    ///
    ///The required attributes are different for a private person than a
    /// company. See parameters documentation below for details.
    ///
    ///
    ///Sends a `PUT` request to `/v1/customers/{customer_id}`
    pub async fn update_customer_v1<'a>(
        &'a self,
        customer_id: i32,
        body: &'a types::UpdateCustomer,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/v1/customers/{}",
            self.baseurl,
            encode_path(&customer_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .put(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "update_customer_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Delete a Customer
    ///
    ///No required attributes to be passed.
    ///
    ///This call will delete a customer. Then the Customer `deleted` attribute
    /// will be true.
    ///
    ///
    ///Sends a `DELETE` request to `/v1/customers/{customer_id}`
    ///
    ///Arguments:
    /// - `customer_id`: Resource identifier (UUID)
    pub async fn delete_a_customer_v1<'a>(
        &'a self,
        customer_id: &'a str,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/v1/customers/{}",
            self.baseurl,
            encode_path(&customer_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self.client.delete(url).headers(header_map).build()?;
        let info = OperationInfo {
            operation_id: "delete_a_customer_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a Customer's details by ID
    ///
    ///Sends a `GET` request to `/v1/customers/{customer_id}/extra_details`
    ///
    ///Arguments:
    /// - `customer_id`: Resource identifier (UUID)
    pub async fn get_customer_s_details_by_id_v1<'a>(
        &'a self,
        customer_id: &'a str,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesGetCustomerDetailsResponse>, Error<()>>
    {
        let url = format!(
            "{}/v1/customers/{}/extra_details",
            self.baseurl,
            encode_path(&customer_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_customer_s_details_by_id_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns vat percentages that are valid on today's date for a Customer by
    /// ID
    ///
    ///Sends a `GET` request to `/v1/customers/{customer_id}/vat-percentages`
    ///
    ///Arguments:
    /// - `customer_id`: Resource identifier (UUID)
    pub async fn get_vat_percentages_for_a_customer_by_id_v1<'a>(
        &'a self,
        customer_id: &'a str,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesGetVatPercentagesForCustomerResponse>,
        Error<()>,
    > {
        let url = format!(
            "{}/v1/customers/{}/vat-percentages",
            self.baseurl,
            encode_path(&customer_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_vat_percentages_for_a_customer_by_id_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Send direct debit authorization to a Customer
    ///
    ///No required attributes to be passed.
    ///
    ///This call will send an e-mail to the customer with a request for an
    /// authorization payment, typically 1 or 2 cents, in order to be able
    /// to direct debit the customer. Only when the customer
    /// pays the authorization payment the direct debit for this customer is
    /// enabled. If so the Customer `mollie_direct_debit_status` will be
    /// `mollie_direct_debit_accepted` and it will have a
    /// `mollie_mandate_id`.
    ///
    ///
    ///Sends a `POST` request to
    /// `/v1/customers/{customer_id}/direct_debit_mandate`
    pub async fn send_direct_debit_authorization_to_a_customer_v1<'a>(
        &'a self,
        customer_id: i32,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/v1/customers/{}/direct_debit_mandate",
            self.baseurl,
            encode_path(&customer_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self.client.post(url).headers(header_map).build()?;
        let info = OperationInfo {
            operation_id: "send_direct_debit_authorization_to_a_customer_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Sets the archived status for a customer
    ///
    ///This call will set the archived status on a customer. Archived customers
    /// act as though deleted, but can be unarchived at a later point
    ///
    ///
    ///Sends a `PUT` request to `/v1/customers/{customer_id}/set_archived`
    ///
    ///Arguments:
    /// - `customer_id`: Resource identifier (UUID)
    /// - `body`
    pub async fn set_customer_archived_v1<'a>(
        &'a self,
        customer_id: &'a str,
        body: &'a types::SetCustomerArchived,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/v1/customers/{}/set_archived",
            self.baseurl,
            encode_path(&customer_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .put(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "set_customer_archived_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of Customers
    ///
    ///A Customer can be either a private person or a company.
    ///
    ///If the `query` is null (e.g `GET /customers`), it will retrieve all
    /// Customers in alphabetical order of `customer_name`.
    ///
    ///Otherwise if a `query` is passed (e.g `GET /customers?query=foo`), it
    /// will search and list only the Customers matching the query, ordered
    /// alphabetically on `customer_name``.
    ///
    ///
    ///Sends a `GET` request to `/customers`
    ///
    ///Arguments:
    /// - `page`: Page of the response (minimum 1)
    /// - `query`: Search query (at least 3 characters)
    pub async fn list_customers<'a>(
        &'a self,
        page: Option<i32>,
        query: Option<&'a str>,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesListCustomersResponse>, Error<()>>
    {
        let url = format!("{}/customers", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .query(&progenitor_client::QueryParam::new("page", &page))
            .query(&progenitor_client::QueryParam::new("query", &query))
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "list_customers",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Creates a Customer
    ///
    ///A Customer can either be a private person (set `is_private` to `true`)
    /// or a company (set `is_private` to `false`).
    ///
    ///The required attributes are different for a private person than a
    /// company. See parameters documentation below for details.
    ///
    ///
    ///Sends a `POST` request to `/customers`
    pub async fn create_customer<'a>(
        &'a self,
        body: &'a types::CreateCustomer,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesResourceCreatedResponse>, Error<()>>
    {
        let url = format!("{}/customers", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "create_customer",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a Customer by ID
    ///
    ///Sends a `GET` request to `/customers/{customer_id}`
    ///
    ///Arguments:
    /// - `customer_id`: Resource identifier (UUID)
    pub async fn get_customer_by_id<'a>(
        &'a self,
        customer_id: &'a str,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesGetCustomerResponse>, Error<()>> {
        let url = format!(
            "{}/customers/{}",
            self.baseurl,
            encode_path(&customer_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_customer_by_id",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Updates a Customer
    ///
    ///A Customer can either be a private person (set `is_private` to `true`)
    /// or a company (set `is_private` to `false`).
    ///
    ///The required attributes are different for a private person than a
    /// company. See parameters documentation below for details.
    ///
    ///
    ///Sends a `PUT` request to `/customers/{customer_id}`
    pub async fn update_customer<'a>(
        &'a self,
        customer_id: i32,
        body: &'a types::UpdateCustomer,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/customers/{}",
            self.baseurl,
            encode_path(&customer_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .put(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "update_customer",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Delete a Customer
    ///
    ///No required attributes to be passed.
    ///
    ///This call will delete a customer. Then the Customer `deleted` attribute
    /// will be true.
    ///
    ///
    ///Sends a `DELETE` request to `/customers/{customer_id}`
    ///
    ///Arguments:
    /// - `customer_id`: Resource identifier (UUID)
    pub async fn delete_a_customer<'a>(
        &'a self,
        customer_id: &'a str,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/customers/{}",
            self.baseurl,
            encode_path(&customer_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self.client.delete(url).headers(header_map).build()?;
        let info = OperationInfo {
            operation_id: "delete_a_customer",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a Customer's details by ID
    ///
    ///Sends a `GET` request to `/customers/{customer_id}/extra_details`
    ///
    ///Arguments:
    /// - `customer_id`: Resource identifier (UUID)
    pub async fn get_customer_s_details_by_id<'a>(
        &'a self,
        customer_id: &'a str,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesGetCustomerDetailsResponse>, Error<()>>
    {
        let url = format!(
            "{}/customers/{}/extra_details",
            self.baseurl,
            encode_path(&customer_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_customer_s_details_by_id",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns vat percentages that are valid on today's date for a Customer by
    /// ID
    ///
    ///Sends a `GET` request to `/customers/{customer_id}/vat-percentages`
    ///
    ///Arguments:
    /// - `customer_id`: Resource identifier (UUID)
    pub async fn get_vat_percentages_for_a_customer_by_id<'a>(
        &'a self,
        customer_id: &'a str,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesGetVatPercentagesForCustomerResponse>,
        Error<()>,
    > {
        let url = format!(
            "{}/customers/{}/vat-percentages",
            self.baseurl,
            encode_path(&customer_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_vat_percentages_for_a_customer_by_id",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Send direct debit authorization to a Customer
    ///
    ///No required attributes to be passed.
    ///
    ///This call will send an e-mail to the customer with a request for an
    /// authorization payment, typically 1 or 2 cents, in order to be able
    /// to direct debit the customer. Only when the customer
    /// pays the authorization payment the direct debit for this customer is
    /// enabled. If so the Customer `mollie_direct_debit_status` will be
    /// `mollie_direct_debit_accepted` and it will have a
    /// `mollie_mandate_id`.
    ///
    ///
    ///Sends a `POST` request to
    /// `/customers/{customer_id}/direct_debit_mandate`
    pub async fn send_direct_debit_authorization_to_a_customer<'a>(
        &'a self,
        customer_id: i32,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/customers/{}/direct_debit_mandate",
            self.baseurl,
            encode_path(&customer_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self.client.post(url).headers(header_map).build()?;
        let info = OperationInfo {
            operation_id: "send_direct_debit_authorization_to_a_customer",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Sets the archived status for a customer
    ///
    ///This call will set the archived status on a customer. Archived customers
    /// act as though deleted, but can be unarchived at a later point
    ///
    ///
    ///Sends a `PUT` request to `/customers/{customer_id}/set_archived`
    ///
    ///Arguments:
    /// - `customer_id`: Resource identifier (UUID)
    /// - `body`
    pub async fn set_customer_archived<'a>(
        &'a self,
        customer_id: &'a str,
        body: &'a types::SetCustomerArchived,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/customers/{}/set_archived",
            self.baseurl,
            encode_path(&customer_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .put(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "set_customer_archived",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of tradenames
    ///
    ///A tradename is the name under which your business trades. The tradename
    /// is often the same as the name in your company's deed of incorporation,
    /// but it can also be different. A business can, for instance, use
    /// different tradenames for different activities.
    ///
    ///GET `/tradenames` it will retrieve all Tradenames in alphabetical order
    /// of `company_name`.
    ///
    ///
    ///Sends a `GET` request to `/v1/tradenames`
    pub async fn list_tradenames_v1<'a>(
        &'a self,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesListTradenamesResponse>, Error<()>>
    {
        let url = format!("{}/v1/tradenames", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "list_tradenames_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of tradenames
    ///
    ///A tradename is the name under which your business trades. The tradename
    /// is often the same as the name in your company's deed of incorporation,
    /// but it can also be different. A business can, for instance, use
    /// different tradenames for different activities.
    ///
    ///GET `/tradenames` it will retrieve all Tradenames in alphabetical order
    /// of `company_name`.
    ///
    ///
    ///Sends a `GET` request to `/tradenames`
    pub async fn list_tradenames<'a>(
        &'a self,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesListTradenamesResponse>, Error<()>>
    {
        let url = format!("{}/tradenames", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "list_tradenames",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns the list of Ledger Accounts that can be used to categorize Line
    /// Items on an Invoice for in your Profit and Loss report.
    ///
    ///
    ///Sends a `GET` request to `/v1/ledger_accounts/invoices`
    pub async fn list_invoice_ledger_accounts_v1<'a>(
        &'a self,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesListLedgerAccountsResponse>, Error<()>>
    {
        let url = format!("{}/v1/ledger_accounts/invoices", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "list_invoice_ledger_accounts_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Sends a `GET` request to `/v1/ledger_accounts/invoices/default`
    pub async fn get_v1_ledger_accounts_invoices_default<'a>(
        &'a self,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!("{}/v1/ledger_accounts/invoices/default", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self.client.get(url).headers(header_map).build()?;
        let info = OperationInfo {
            operation_id: "get_v1_ledger_accounts_invoices_default",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns the list of Ledger Accounts that can be used to categorize Line
    /// Items on an Invoice for in your Profit and Loss report.
    ///
    ///
    ///Sends a `GET` request to `/ledger_accounts/invoices`
    pub async fn list_invoice_ledger_accounts<'a>(
        &'a self,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesListLedgerAccountsResponse>, Error<()>>
    {
        let url = format!("{}/ledger_accounts/invoices", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "list_invoice_ledger_accounts",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Sends a `GET` request to `/ledger_accounts/invoices/default`
    pub async fn get_ledger_accounts_invoices_default<'a>(
        &'a self,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!("{}/ledger_accounts/invoices/default", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self.client.get(url).headers(header_map).build()?;
        let info = OperationInfo {
            operation_id: "get_ledger_accounts_invoices_default",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of labels
    ///
    ///GET `/labels` will retrieve all Labels in alphabetical order of
    /// `description`.
    ///
    ///
    ///Sends a `GET` request to `/v1/labels`
    pub async fn list_labels_v1<'a>(
        &'a self,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesListLabelsResponse>, Error<()>> {
        let url = format!("{}/v1/labels", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "list_labels_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Create a label
    ///
    ///POST `/labels` Will create a label and return a representative uuid.
    ///
    ///
    ///Sends a `POST` request to `/v1/labels`
    pub async fn create_a_label_v1<'a>(
        &'a self,
        body: &'a types::CreateLabel,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesResourceCreatedResponse>, Error<()>>
    {
        let url = format!("{}/v1/labels", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "create_a_label_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of labels
    ///
    ///GET `/labels` will retrieve all Labels in alphabetical order of
    /// `description`.
    ///
    ///
    ///Sends a `GET` request to `/labels`
    pub async fn list_labels<'a>(
        &'a self,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesListLabelsResponse>, Error<()>> {
        let url = format!("{}/labels", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "list_labels",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Create a label
    ///
    ///POST `/labels` Will create a label and return a representative uuid.
    ///
    ///
    ///Sends a `POST` request to `/labels`
    pub async fn create_a_label<'a>(
        &'a self,
        body: &'a types::CreateLabel,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesResourceCreatedResponse>, Error<()>>
    {
        let url = format!("{}/labels", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "create_a_label",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Get the current Organization
    ///
    ///Sends a `GET` request to `/v1/organizations/me`
    pub async fn get_the_organization_associated_with_the_api_credentials_v1<'a>(
        &'a self,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesGetOrganizationResponse>, Error<()>>
    {
        let url = format!("{}/v1/organizations/me", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_the_organization_associated_with_the_api_credentials_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Get the current Organization
    ///
    ///Sends a `GET` request to `/organizations/me`
    pub async fn get_the_organization_associated_with_the_api_credentials<'a>(
        &'a self,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesGetOrganizationResponse>, Error<()>>
    {
        let url = format!("{}/organizations/me", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_the_organization_associated_with_the_api_credentials",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of Loonjournaalposten
    ///
    ///
    ///If the `year` is null (e.g `GET /payroll/loonjournaalposten`), it will
    /// retrieve all Loonjournaalposten ordered by `period_date`.
    ///
    ///Otherwise if a `year` is passed (e.g `GET
    /// /payroll/loonjournaalposten?year=2022`), it will search and list only
    /// the Loonjournaalposten matching the year, ordered by `period_date`.
    ///
    ///
    ///Sends a `GET` request to `/v1/loonjournaalposten`
    ///
    ///Arguments:
    /// - `year`: The year to get the Loonjournaalposten for
    pub async fn list_loonjournaalposten_v1<'a>(
        &'a self,
        year: Option<&'a str>,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesListLoonjournaalpostenResponse>,
        Error<()>,
    > {
        let url = format!("{}/v1/loonjournaalposten", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .query(&progenitor_client::QueryParam::new("year", &year))
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "list_loonjournaalposten_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Create a Loonjournaalpost
    ///
    ///POST `/loonjournaalposten` Will create a Loonjournaalpost and return a
    /// representative uuid.
    ///
    ///
    ///Sends a `POST` request to `/v1/loonjournaalposten`
    pub async fn create_a_loonjournaalpost_v1<'a>(
        &'a self,
        body: &'a types::CreateLoonjournaalpost,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesResourceCreatedResponse>, Error<()>>
    {
        let url = format!("{}/v1/loonjournaalposten", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "create_a_loonjournaalpost_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Update a Loonjournaalpost
    ///
    ///Update a Loonjournaalpost by ID
    ///
    ///
    ///Sends a `PUT` request to `/v1/loonjournaalposten/{loonjournaalpost_id}`
    ///
    ///Arguments:
    /// - `loonjournaalpost_id`: Resource identifier (UUID)
    /// - `body`
    pub async fn update_a_loonjournaalpost_v1<'a>(
        &'a self,
        loonjournaalpost_id: &'a str,
        body: &'a types::UpdateLoonjournaalpost,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/v1/loonjournaalposten/{}",
            self.baseurl,
            encode_path(&loonjournaalpost_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .put(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "update_a_loonjournaalpost_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Delete a Loonjournaalpost
    ///
    ///No required attributes to be passed.
    ///
    ///This call will delete a loonjournaalpost.
    ///
    ///
    ///Sends a `DELETE` request to
    /// `/v1/loonjournaalposten/{loonjournaalpost_id}`
    ///
    ///Arguments:
    /// - `loonjournaalpost_id`: Resource identifier (UUID)
    pub async fn delete_a_loonjournaalpost_v1<'a>(
        &'a self,
        loonjournaalpost_id: &'a str,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/v1/loonjournaalposten/{}",
            self.baseurl,
            encode_path(&loonjournaalpost_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self.client.delete(url).headers(header_map).build()?;
        let info = OperationInfo {
            operation_id: "delete_a_loonjournaalpost_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of Loonjournaalposten
    ///
    ///
    ///If the `year` is null (e.g `GET /payroll/loonjournaalposten`), it will
    /// retrieve all Loonjournaalposten ordered by `period_date`.
    ///
    ///Otherwise if a `year` is passed (e.g `GET
    /// /payroll/loonjournaalposten?year=2022`), it will search and list only
    /// the Loonjournaalposten matching the year, ordered by `period_date`.
    ///
    ///
    ///Sends a `GET` request to `/loonjournaalposten`
    ///
    ///Arguments:
    /// - `year`: The year to get the Loonjournaalposten for
    pub async fn list_loonjournaalposten<'a>(
        &'a self,
        year: Option<&'a str>,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesListLoonjournaalpostenResponse>,
        Error<()>,
    > {
        let url = format!("{}/loonjournaalposten", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .query(&progenitor_client::QueryParam::new("year", &year))
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "list_loonjournaalposten",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Create a Loonjournaalpost
    ///
    ///POST `/loonjournaalposten` Will create a Loonjournaalpost and return a
    /// representative uuid.
    ///
    ///
    ///Sends a `POST` request to `/loonjournaalposten`
    pub async fn create_a_loonjournaalpost<'a>(
        &'a self,
        body: &'a types::CreateLoonjournaalpost,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesResourceCreatedResponse>, Error<()>>
    {
        let url = format!("{}/loonjournaalposten", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "create_a_loonjournaalpost",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Update a Loonjournaalpost
    ///
    ///Update a Loonjournaalpost by ID
    ///
    ///
    ///Sends a `PUT` request to `/loonjournaalposten/{loonjournaalpost_id}`
    ///
    ///Arguments:
    /// - `loonjournaalpost_id`: Resource identifier (UUID)
    /// - `body`
    pub async fn update_a_loonjournaalpost<'a>(
        &'a self,
        loonjournaalpost_id: &'a str,
        body: &'a types::UpdateLoonjournaalpost,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/loonjournaalposten/{}",
            self.baseurl,
            encode_path(&loonjournaalpost_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .put(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "update_a_loonjournaalpost",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Delete a Loonjournaalpost
    ///
    ///No required attributes to be passed.
    ///
    ///This call will delete a loonjournaalpost.
    ///
    ///
    ///Sends a `DELETE` request to `/loonjournaalposten/{loonjournaalpost_id}`
    ///
    ///Arguments:
    /// - `loonjournaalpost_id`: Resource identifier (UUID)
    pub async fn delete_a_loonjournaalpost<'a>(
        &'a self,
        loonjournaalpost_id: &'a str,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/loonjournaalposten/{}",
            self.baseurl,
            encode_path(&loonjournaalpost_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self.client.delete(url).headers(header_map).build()?;
        let info = OperationInfo {
            operation_id: "delete_a_loonjournaalpost",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a summary of invoices for the current year
    ///
    ///Gets summarized Invoice data intended for dashboard display. Summaries
    /// reflect invoices for the current year, grouped by payment status.
    ///
    ///
    ///Sends a `GET` request to `/v1/reports/summaries/invoices`
    pub async fn dashboard_invoices_v1<'a>(
        &'a self,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesReportsSummariesGetInvoicesResponse>,
        Error<()>,
    > {
        let url = format!("{}/v1/reports/summaries/invoices", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "dashboard_invoices_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of summarized btw periods
    ///
    ///Gets a list summarized BTW period data intended for dashboard display.
    ///
    ///
    ///Sends a `GET` request to `/v1/reports/summaries/btw`
    pub async fn dashboard_btw_v1<'a>(
        &'a self,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesReportsSummariesGetBtwResponse>,
        Error<()>,
    > {
        let url = format!("{}/v1/reports/summaries/btw", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "dashboard_btw_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns key organization balances for the current date
    ///
    ///Return organization balances for dashboard display. Balances presented
    /// are reflective of the current date.
    ///
    ///
    ///Sends a `GET` request to `/v1/reports/summaries/balance`
    pub async fn dashboard_balance_v1<'a>(
        &'a self,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesReportsSummariesGetBalancesResponse>,
        Error<()>,
    > {
        let url = format!("{}/v1/reports/summaries/balance", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "dashboard_balance_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a summary of profit and loss for the current year
    ///
    ///Gets a summarized report for profit and loss this year up until the
    /// current date.
    ///
    ///
    ///Sends a `GET` request to `/v1/reports/summaries/profit_and_loss`
    pub async fn dashboard_profit_and_loss_v1<'a>(
        &'a self,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesReportsSummariesGetProfitAndLossReponse>,
        Error<()>,
    > {
        let url = format!("{}/v1/reports/summaries/profit_and_loss", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "dashboard_profit_and_loss_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a summary of bank accounts, cash and liquid assets
    ///
    ///Returns summaries of all organization bank accounts, liquid assets and
    /// cash balances intended for dashboard display.
    ///
    ///
    ///Sends a `GET` request to `/v1/reports/summaries/cash_and_bank`
    pub async fn dashboard_cash_and_bank_v1<'a>(
        &'a self,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesReportsSummariesGetCashAndBankResponse>,
        Error<()>,
    > {
        let url = format!("{}/v1/reports/summaries/cash_and_bank", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "dashboard_cash_and_bank_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a summary of invoices for the current year
    ///
    ///Gets summarized Invoice data intended for dashboard display. Summaries
    /// reflect invoices for the current year, grouped by payment status.
    ///
    ///
    ///Sends a `GET` request to `/reports/summaries/invoices`
    pub async fn dashboard_invoices<'a>(
        &'a self,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesReportsSummariesGetInvoicesResponse>,
        Error<()>,
    > {
        let url = format!("{}/reports/summaries/invoices", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "dashboard_invoices",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of summarized btw periods
    ///
    ///Gets a list summarized BTW period data intended for dashboard display.
    ///
    ///
    ///Sends a `GET` request to `/reports/summaries/btw`
    pub async fn dashboard_btw<'a>(
        &'a self,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesReportsSummariesGetBtwResponse>,
        Error<()>,
    > {
        let url = format!("{}/reports/summaries/btw", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "dashboard_btw",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns key organization balances for the current date
    ///
    ///Return organization balances for dashboard display. Balances presented
    /// are reflective of the current date.
    ///
    ///
    ///Sends a `GET` request to `/reports/summaries/balance`
    pub async fn dashboard_balance<'a>(
        &'a self,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesReportsSummariesGetBalancesResponse>,
        Error<()>,
    > {
        let url = format!("{}/reports/summaries/balance", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "dashboard_balance",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a summary of profit and loss for the current year
    ///
    ///Gets a summarized report for profit and loss this year up until the
    /// current date.
    ///
    ///
    ///Sends a `GET` request to `/reports/summaries/profit_and_loss`
    pub async fn dashboard_profit_and_loss<'a>(
        &'a self,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesReportsSummariesGetProfitAndLossReponse>,
        Error<()>,
    > {
        let url = format!("{}/reports/summaries/profit_and_loss", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "dashboard_profit_and_loss",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a summary of bank accounts, cash and liquid assets
    ///
    ///Returns summaries of all organization bank accounts, liquid assets and
    /// cash balances intended for dashboard display.
    ///
    ///
    ///Sends a `GET` request to `/reports/summaries/cash_and_bank`
    pub async fn dashboard_cash_and_bank<'a>(
        &'a self,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesReportsSummariesGetCashAndBankResponse>,
        Error<()>,
    > {
        let url = format!("{}/reports/summaries/cash_and_bank", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "dashboard_cash_and_bank",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Upload images to jortt
    ///
    ///A simple endpoint where one can upload images to jortt, typically used
    /// to upload receipts.
    ///
    ///
    ///Sends a `POST` request to `/v1/inbox/images`
    pub async fn upload_receipt_v1<'a>(
        &'a self,
        body: &'a types::UploadReceipt,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!("{}/v1/inbox/images", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "upload_receipt_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Upload images to jortt
    ///
    ///A simple endpoint where one can upload images to jortt, typically used
    /// to upload receipts.
    ///
    ///
    ///Sends a `POST` request to `/inbox/images`
    pub async fn upload_receipt<'a>(
        &'a self,
        body: &'a types::UploadReceipt,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!("{}/inbox/images", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "upload_receipt",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of Projects
    ///
    ///Returns a paginated list of projects ordered by creation date. 10 items
    /// are provided per page
    ///
    ///
    ///Sends a `GET` request to `/v1/projects`
    ///
    ///Arguments:
    /// - `page`: Page of the response (minimum 1)
    pub async fn list_projects_v1<'a>(
        &'a self,
        page: Option<i32>,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesListProjectsResponse>, Error<()>> {
        let url = format!("{}/v1/projects", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .query(&progenitor_client::QueryParam::new("page", &page))
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "list_projects_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Creates a Project
    ///
    ///Creates a Project
    ///
    ///
    ///Sends a `POST` request to `/v1/projects`
    pub async fn create_project_v1<'a>(
        &'a self,
        body: &'a types::CreateProject,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesResourceCreatedResponse>, Error<()>>
    {
        let url = format!("{}/v1/projects", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "create_project_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a Project
    ///
    ///Returns a Projects wrapped in a data object
    ///
    ///
    ///Sends a `GET` request to `/v1/projects/{id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) for the owning Project
    pub async fn get_project_v1<'a>(
        &'a self,
        id: &'a str,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesGetProjectResponse>, Error<()>> {
        let url = format!(
            "{}/v1/projects/{}",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_project_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Updates a Project
    ///
    ///Updates a project
    ///
    ///
    ///Sends a `PUT` request to `/v1/projects/{id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) for the owning Project
    /// - `body`
    pub async fn update_project_v1<'a>(
        &'a self,
        id: &'a str,
        body: &'a types::UpdateProject,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/v1/projects/{}",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .put(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "update_project_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Deletes a Project
    ///
    ///Deletes a project
    ///
    ///
    ///Sends a `DELETE` request to `/v1/projects/{id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) for the owning Project
    pub async fn delete_project_v1<'a>(
        &'a self,
        id: &'a str,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/v1/projects/{}",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self.client.delete(url).headers(header_map).build()?;
        let info = OperationInfo {
            operation_id: "delete_project_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Creates an invoice based on project line items
    ///
    ///Creates an invoice based on the given project line items for the
    /// customer associated with said project. Invoiced line items will be
    /// marked as invoiced under the created invoice. Returns the resource
    /// ID for the newly created invoice.
    ///
    ///
    ///Sends a `POST` request to `/v1/projects/{id}/invoice`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) for the owning Project
    /// - `body`
    pub async fn invoice_project_v1<'a>(
        &'a self,
        id: &'a str,
        body: &'a types::InvoiceProject,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesResourceCreatedResponse>, Error<()>>
    {
        let url = format!(
            "{}/v1/projects/{}/invoice",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "invoice_project_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of Project Line Items
    ///
    ///Returns a paginated list of line items for the given project id ordered
    /// by creation date. 100 items are provided per page
    ///
    ///
    ///Sends a `GET` request to `/v1/projects/{id}/line_items`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    /// - `end_date`: date to fetch data until (exclusive)
    /// - `page`: Page of the response (minimum 1)
    /// - `start_date`: date to fetch data from (inclusive)
    /// - `status_filter`: status used to filter project line items
    pub async fn list_project_line_items_v1<'a>(
        &'a self,
        id: &'a str,
        end_date: Option<&'a ::chrono::naive::NaiveDate>,
        page: Option<i32>,
        start_date: Option<&'a ::chrono::naive::NaiveDate>,
        status_filter: Option<types::ListProjectLineItemsV1StatusFilter>,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesListProjectLineItemsResponse>, Error<()>>
    {
        let url = format!(
            "{}/v1/projects/{}/line_items",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .query(&progenitor_client::QueryParam::new("end_date", &end_date))
            .query(&progenitor_client::QueryParam::new("page", &page))
            .query(&progenitor_client::QueryParam::new(
                "start_date",
                &start_date,
            ))
            .query(&progenitor_client::QueryParam::new(
                "status_filter",
                &status_filter,
            ))
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "list_project_line_items_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Creates a Project Line Item
    ///
    ///Add a project line item to given project.
    ///
    ///
    ///Sends a `POST` request to `/v1/projects/{id}/line_items`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) for the owning Project
    /// - `body`
    pub async fn create_project_line_item_v1<'a>(
        &'a self,
        id: &'a str,
        body: &'a types::V1ProjectsIdLineItems,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/v1/projects/{}/line_items",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "create_project_line_item_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of Project Line Item summaries
    ///
    ///Returns a list of monthly summaries for project line items.
    ///
    ///
    ///Sends a `GET` request to `/v1/projects/{id}/line_items/summary`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) for the Project
    /// - `end_date`: date to fetch data until (inclusive)
    /// - `period`: period of the summaries you wish to fetch. one of [year,
    ///   month, day]. Defaults to month
    /// - `start_date`: date to fetch data from (inclusive)
    pub async fn get_project_line_item_summary_v1<'a>(
        &'a self,
        id: &'a str,
        end_date: Option<&'a ::chrono::naive::NaiveDate>,
        period: Option<&'a str>,
        start_date: Option<&'a ::chrono::naive::NaiveDate>,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesGetProjectLineItemsSummaryResponse>,
        Error<()>,
    > {
        let url = format!(
            "{}/v1/projects/{}/line_items/summary",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .query(&progenitor_client::QueryParam::new("end_date", &end_date))
            .query(&progenitor_client::QueryParam::new("period", &period))
            .query(&progenitor_client::QueryParam::new(
                "start_date",
                &start_date,
            ))
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_project_line_item_summary_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a Project Line Item
    ///
    ///Returns a given Project Line Item wrapped in a data object.
    ///
    ///
    ///Sends a `GET` request to `/v1/projects/{id}/line_items/{line_item_id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) for the owning Project
    /// - `line_item_id`: ID of the line item to update
    pub async fn get_project_line_item_v1<'a>(
        &'a self,
        id: &'a str,
        line_item_id: i32,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesGetProjectLineItemResponse>, Error<()>>
    {
        let url = format!(
            "{}/v1/projects/{}/line_items/{}",
            self.baseurl,
            encode_path(&id.to_string()),
            encode_path(&line_item_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_project_line_item_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Updates a Project Line item
    ///
    ///Update the given project line item.
    ///
    ///
    ///Sends a `PUT` request to `/v1/projects/{id}/line_items/{line_item_id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) for the Project
    /// - `line_item_id`: ID of the line item to update
    /// - `body`
    pub async fn update_project_line_item_v1<'a>(
        &'a self,
        id: &'a str,
        line_item_id: i32,
        body: &'a types::V1ProjectsIdLineItems,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/v1/projects/{}/line_items/{}",
            self.baseurl,
            encode_path(&id.to_string()),
            encode_path(&line_item_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .put(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "update_project_line_item_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Deletes a Project Line item
    ///
    ///Delete the given project line item.
    ///
    ///
    ///Sends a `DELETE` request to
    /// `/v1/projects/{id}/line_items/{line_item_id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) for the owning Project
    /// - `line_item_id`: ID of the line item to update
    pub async fn delete_project_line_item_v1<'a>(
        &'a self,
        id: &'a str,
        line_item_id: i32,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/v1/projects/{}/line_items/{}",
            self.baseurl,
            encode_path(&id.to_string()),
            encode_path(&line_item_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self.client.delete(url).headers(header_map).build()?;
        let info = OperationInfo {
            operation_id: "delete_project_line_item_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of Projects
    ///
    ///Returns a paginated list of projects ordered by creation date. 10 items
    /// are provided per page
    ///
    ///
    ///Sends a `GET` request to `/projects`
    ///
    ///Arguments:
    /// - `page`: Page of the response (minimum 1)
    pub async fn list_projects<'a>(
        &'a self,
        page: Option<i32>,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesListProjectsResponse>, Error<()>> {
        let url = format!("{}/projects", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .query(&progenitor_client::QueryParam::new("page", &page))
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "list_projects",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Creates a Project
    ///
    ///Creates a Project
    ///
    ///
    ///Sends a `POST` request to `/projects`
    pub async fn create_project<'a>(
        &'a self,
        body: &'a types::CreateProject,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesResourceCreatedResponse>, Error<()>>
    {
        let url = format!("{}/projects", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "create_project",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a Project
    ///
    ///Returns a Projects wrapped in a data object
    ///
    ///
    ///Sends a `GET` request to `/projects/{id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) for the owning Project
    pub async fn get_project<'a>(
        &'a self,
        id: &'a str,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesGetProjectResponse>, Error<()>> {
        let url = format!("{}/projects/{}", self.baseurl, encode_path(&id.to_string()),);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_project",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Updates a Project
    ///
    ///Updates a project
    ///
    ///
    ///Sends a `PUT` request to `/projects/{id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) for the owning Project
    /// - `body`
    pub async fn update_project<'a>(
        &'a self,
        id: &'a str,
        body: &'a types::UpdateProject,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!("{}/projects/{}", self.baseurl, encode_path(&id.to_string()),);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .put(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "update_project",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Deletes a Project
    ///
    ///Deletes a project
    ///
    ///
    ///Sends a `DELETE` request to `/projects/{id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) for the owning Project
    pub async fn delete_project<'a>(&'a self, id: &'a str) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!("{}/projects/{}", self.baseurl, encode_path(&id.to_string()),);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self.client.delete(url).headers(header_map).build()?;
        let info = OperationInfo {
            operation_id: "delete_project",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Creates an invoice based on project line items
    ///
    ///Creates an invoice based on the given project line items for the
    /// customer associated with said project. Invoiced line items will be
    /// marked as invoiced under the created invoice. Returns the resource
    /// ID for the newly created invoice.
    ///
    ///
    ///Sends a `POST` request to `/projects/{id}/invoice`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) for the owning Project
    /// - `body`
    pub async fn invoice_project<'a>(
        &'a self,
        id: &'a str,
        body: &'a types::InvoiceProject,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesResourceCreatedResponse>, Error<()>>
    {
        let url = format!(
            "{}/projects/{}/invoice",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "invoice_project",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of Project Line Items
    ///
    ///Returns a paginated list of line items for the given project id ordered
    /// by creation date. 100 items are provided per page
    ///
    ///
    ///Sends a `GET` request to `/projects/{id}/line_items`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID)
    /// - `end_date`: date to fetch data until (exclusive)
    /// - `page`: Page of the response (minimum 1)
    /// - `start_date`: date to fetch data from (inclusive)
    /// - `status_filter`: status used to filter project line items
    pub async fn list_project_line_items<'a>(
        &'a self,
        id: &'a str,
        end_date: Option<&'a ::chrono::naive::NaiveDate>,
        page: Option<i32>,
        start_date: Option<&'a ::chrono::naive::NaiveDate>,
        status_filter: Option<types::ListProjectLineItemsStatusFilter>,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesListProjectLineItemsResponse>, Error<()>>
    {
        let url = format!(
            "{}/projects/{}/line_items",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .query(&progenitor_client::QueryParam::new("end_date", &end_date))
            .query(&progenitor_client::QueryParam::new("page", &page))
            .query(&progenitor_client::QueryParam::new(
                "start_date",
                &start_date,
            ))
            .query(&progenitor_client::QueryParam::new(
                "status_filter",
                &status_filter,
            ))
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "list_project_line_items",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Creates a Project Line Item
    ///
    ///Add a project line item to given project.
    ///
    ///
    ///Sends a `POST` request to `/projects/{id}/line_items`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) for the owning Project
    /// - `body`
    pub async fn create_project_line_item<'a>(
        &'a self,
        id: &'a str,
        body: &'a types::ProjectsIdLineItems,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/projects/{}/line_items",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .post(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "create_project_line_item",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a list of Project Line Item summaries
    ///
    ///Returns a list of monthly summaries for project line items.
    ///
    ///
    ///Sends a `GET` request to `/projects/{id}/line_items/summary`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) for the Project
    /// - `end_date`: date to fetch data until (inclusive)
    /// - `period`: period of the summaries you wish to fetch. one of [year,
    ///   month, day]. Defaults to month
    /// - `start_date`: date to fetch data from (inclusive)
    pub async fn get_project_line_item_summary<'a>(
        &'a self,
        id: &'a str,
        end_date: Option<&'a ::chrono::naive::NaiveDate>,
        period: Option<&'a str>,
        start_date: Option<&'a ::chrono::naive::NaiveDate>,
    ) -> Result<
        ResponseValue<types::JorttV1EntitiesResponsesGetProjectLineItemsSummaryResponse>,
        Error<()>,
    > {
        let url = format!(
            "{}/projects/{}/line_items/summary",
            self.baseurl,
            encode_path(&id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .query(&progenitor_client::QueryParam::new("end_date", &end_date))
            .query(&progenitor_client::QueryParam::new("period", &period))
            .query(&progenitor_client::QueryParam::new(
                "start_date",
                &start_date,
            ))
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_project_line_item_summary",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Returns a Project Line Item
    ///
    ///Returns a given Project Line Item wrapped in a data object.
    ///
    ///
    ///Sends a `GET` request to `/projects/{id}/line_items/{line_item_id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) for the owning Project
    /// - `line_item_id`: ID of the line item to update
    pub async fn get_project_line_item<'a>(
        &'a self,
        id: &'a str,
        line_item_id: i32,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesGetProjectLineItemResponse>, Error<()>>
    {
        let url = format!(
            "{}/projects/{}/line_items/{}",
            self.baseurl,
            encode_path(&id.to_string()),
            encode_path(&line_item_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "get_project_line_item",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Updates a Project Line item
    ///
    ///Update the given project line item.
    ///
    ///
    ///Sends a `PUT` request to `/projects/{id}/line_items/{line_item_id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) for the Project
    /// - `line_item_id`: ID of the line item to update
    /// - `body`
    pub async fn update_project_line_item<'a>(
        &'a self,
        id: &'a str,
        line_item_id: i32,
        body: &'a types::ProjectsIdLineItems,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/projects/{}/line_items/{}",
            self.baseurl,
            encode_path(&id.to_string()),
            encode_path(&line_item_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .put(url)
            .json(&body)
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "update_project_line_item",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            201u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Deletes a Project Line item
    ///
    ///Delete the given project line item.
    ///
    ///
    ///Sends a `DELETE` request to `/projects/{id}/line_items/{line_item_id}`
    ///
    ///Arguments:
    /// - `id`: Resource identifier (UUID) for the owning Project
    /// - `line_item_id`: ID of the line item to update
    pub async fn delete_project_line_item<'a>(
        &'a self,
        id: &'a str,
        line_item_id: i32,
    ) -> Result<ResponseValue<()>, Error<()>> {
        let url = format!(
            "{}/projects/{}/line_items/{}",
            self.baseurl,
            encode_path(&id.to_string()),
            encode_path(&line_item_id.to_string()),
        );
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self.client.delete(url).headers(header_map).build()?;
        let info = OperationInfo {
            operation_id: "delete_project_line_item",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            204u16 => Ok(ResponseValue::empty(response)),
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Request an upload URL for attachments
    ///
    ///Returns an upload URL that can be used to upload attachments to be sent
    /// with invoice emails though the `attachment_ids` parameter.
    ///
    ///
    ///Sends a `GET` request to `/v1/files/put_url`
    ///
    ///Arguments:
    /// - `content_length`: The content length of the file to be uploaded
    /// - `id`: Resource identifier (UUID)
    /// - `mime_type`: The MIME type of the file to be uploaded
    /// - `name`: The name of the file to be uploaded
    pub async fn upload_url_for_attachments_v1<'a>(
        &'a self,
        content_length: i64,
        id: &'a str,
        mime_type: &'a str,
        name: &'a str,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesGetFilePutUrlResponse>, Error<()>>
    {
        let url = format!("{}/v1/files/put_url", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .query(&progenitor_client::QueryParam::new(
                "content_length",
                &content_length,
            ))
            .query(&progenitor_client::QueryParam::new("id", &id))
            .query(&progenitor_client::QueryParam::new("mime_type", &mime_type))
            .query(&progenitor_client::QueryParam::new("name", &name))
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "upload_url_for_attachments_v1",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }

    ///Request an upload URL for attachments
    ///
    ///Returns an upload URL that can be used to upload attachments to be sent
    /// with invoice emails though the `attachment_ids` parameter.
    ///
    ///
    ///Sends a `GET` request to `/files/put_url`
    ///
    ///Arguments:
    /// - `content_length`: The content length of the file to be uploaded
    /// - `id`: Resource identifier (UUID)
    /// - `mime_type`: The MIME type of the file to be uploaded
    /// - `name`: The name of the file to be uploaded
    pub async fn upload_url_for_attachments<'a>(
        &'a self,
        content_length: i64,
        id: &'a str,
        mime_type: &'a str,
        name: &'a str,
    ) -> Result<ResponseValue<types::JorttV1EntitiesResponsesGetFilePutUrlResponse>, Error<()>>
    {
        let url = format!("{}/files/put_url", self.baseurl,);
        let mut header_map = ::reqwest::header::HeaderMap::with_capacity(1usize);
        header_map.append(
            ::reqwest::header::HeaderName::from_static("api-version"),
            ::reqwest::header::HeaderValue::from_static(Self::api_version()),
        );
        #[allow(unused_mut)]
        let mut request = self
            .client
            .get(url)
            .header(
                ::reqwest::header::ACCEPT,
                ::reqwest::header::HeaderValue::from_static("application/json"),
            )
            .query(&progenitor_client::QueryParam::new(
                "content_length",
                &content_length,
            ))
            .query(&progenitor_client::QueryParam::new("id", &id))
            .query(&progenitor_client::QueryParam::new("mime_type", &mime_type))
            .query(&progenitor_client::QueryParam::new("name", &name))
            .headers(header_map)
            .build()?;
        let info = OperationInfo {
            operation_id: "upload_url_for_attachments",
        };
        self.pre(&mut request, &info).await?;
        let result = self.exec(request, &info).await;
        self.post(&result, &info).await?;
        let response = result?;
        match response.status().as_u16() {
            200u16 => ResponseValue::from_response(response).await,
            _ => Err(Error::UnexpectedResponse(response)),
        }
    }
}

/// Items consumers will typically use such as the Client.
pub mod prelude {
    #[allow(unused_imports)]
    pub use super::Client;
}
