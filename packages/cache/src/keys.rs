pub const STOREFRONT_PRODUCT_PAGE_PREFIX: &str = "storefront:product-page:";

pub fn storefront_product_page(handle: &str) -> String {
    format!("{STOREFRONT_PRODUCT_PAGE_PREFIX}{handle}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_storefront_product_page_key() {
        assert_eq!(
            storefront_product_page("classic-mug"),
            "storefront:product-page:classic-mug"
        );
    }
}
