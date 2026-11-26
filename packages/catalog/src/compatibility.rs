use serde::Deserialize;
use crate::NewProduct;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct ExternalProduct {
    pub name: String,
    pub slug: String,
    pub price: u32,
    pub stock: u32,
    pub is_visible: bool,
}


pub fn adapt_external_product(external: ExternalProduct) -> NewProduct {
    NewProduct {
        title: external.name,
        handle: external.slug,
        description: None,
        price_cents: external.price,
        inventory_quantity: external.stock,
        published: external.is_visible,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn external_product_fixture_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/external-product.json")
    }

    fn load_external_product_fixture() -> ExternalProduct {
        let path = external_product_fixture_path();
        let bytes = fs::read(&path).unwrap_or_else(|error| {
            panic!("failed to read {}: {error}", path.display());
        });
        serde_json::from_slice(&bytes).unwrap_or_else(|error| {
            panic!("failed to parse {}: {error}", path.display());
        })
    }

    #[test]
    fn fixture_maps_to_native_new_product() {
        let path = external_product_fixture_path();
        let bytes = fs::read(&path).unwrap_or_else(|error| {
            panic!("failed to read {}: {error}", path.display());
        });
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or_else(|error| {
            panic!("failed to parse {}: {error}", path.display());
        });
        let object = json
            .as_object()
            .unwrap_or_else(|| panic!("{} must be a JSON object", path.display()));
        for key in ["name", "slug", "price", "stock", "is_visible"] {
            assert!(
                object.contains_key(key),
                "{} missing external key `{key}`",
                path.display()
            );
        }

        let external = load_external_product_fixture();
        let native = adapt_external_product(external);

        assert_eq!(native.title, "Coffee Mug");
        assert_eq!(native.handle, "coffee-mug");
        assert_eq!(native.description, None);
        assert_eq!(native.price_cents, 2500);
        assert_eq!(native.inventory_quantity, 12);
        assert!(native.published);
    }
}
