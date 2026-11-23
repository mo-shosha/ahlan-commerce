use super::context::ProductPageContext;

pub fn render_product_page(context: &ProductPageContext) -> String {
    let title = escape_html(&context.title);
    let price = format_price_cents(context.price_cents);
    let availability = inventory_message(context.inventory_quantity);

    format!(
        r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <title>{title}</title>
</head>
<body>
  <main>
    <h1>{title}</h1>
    <p class="price">{price}</p>
    <p class="availability">{availability}</p>
  </main>
</body>
</html>
"#
    )
}

fn format_price_cents(price_cents: u32) -> String {
    let dollars = price_cents / 100;
    let cents = price_cents % 100;
    format!("${dollars}.{cents:02}")
}

fn inventory_message(quantity: u32) -> String {
    if quantity == 0 {
        "Out of stock".to_string()
    } else {
        format!("In stock ({quantity} available)")
    }
}

fn escape_html(value: &str) -> String {
    let mut escaped = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#39;"),
            _ => escaped.push(ch),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};

    fn sample_context() -> ProductPageContext {
        ProductPageContext {
            product_id: "018f7b2a-9f62-7d0c-8c4f-7a1f37c1d001".to_string(),
            title: "Coffee Mug".to_string(),
            handle: "coffee-mug".to_string(),
            price_cents: 2_500,
            inventory_quantity: 12,
            product_updated_at: Utc.with_ymd_and_hms(2026, 6, 13, 10, 30, 0).unwrap(),
        }
    }

    #[test]
    fn renders_title_price_and_availability() {
        let html = render_product_page(&sample_context());

        assert!(html.contains("<h1>Coffee Mug</h1>"), "{html}");
        assert!(html.contains(r#"<p class="price">$25.00</p>"#), "{html}");
        assert!(
            html.contains(r#"<p class="availability">In stock (12 available)</p>"#),
            "{html}"
        );
    }

    #[test]
    fn out_of_stock_message() {
        let mut context = sample_context();
        context.inventory_quantity = 0;

        let html = render_product_page(&context);

        assert!(html.contains("Out of stock"), "{html}");
    }

    #[test]
    fn escapes_html_in_title() {
        let mut context = sample_context();
        context.title = r#"Mug <script>alert("x")</script>"#.to_string();

        let html = render_product_page(&context);

        assert!(!html.contains("<script>"), "{html}");
        assert!(html.contains("&lt;script&gt;"), "{html}");
    }
}
