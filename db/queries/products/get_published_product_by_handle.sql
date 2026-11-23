--! get_published_product_by_handle : (description?, published_at?)
select id, title, handle, description, price_cents, inventory_quantity,
       published, published_at, created_at, updated_at
from products
where handle = :handle
  and published = true;
