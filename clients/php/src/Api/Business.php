<?php
// Made by clients/make.mjs from /v1/openapi.json. Do not change it by hand.

namespace WavePost\Api;

use WavePost\{File, Gateway, NotGiven, Types};

/**
 * @phpstan-import-type Business from Types
 * @phpstan-import-type CollectionState from Types
 * @phpstan-import-type Collections from Types
 * @phpstan-import-type Done from Types
 * @phpstan-import-type Media from Types
 * @phpstan-import-type NewOpening from Types
 * @phpstan-import-type Order from Types
 * @phpstan-import-type Product from Types
 * @phpstan-import-type Products from Types
 */
final class Business
{
    public function __construct(private readonly Gateway $gateway)
    {
    }

    /**
     * Put products of this number together under one name.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $name At most 30 characters.
     * @param list<string> $products The ids of the products.
     * @return CollectionState
     */
    public function addCollection(string $device, string $name, array $products, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/business/collections', get_defined_vars());
    }

    /**
     * Add a product to the catalog of this number. The first one makes the catalog too.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $name The name of the product, as customers see it.
     * @param list<Media> $pictures 1 to 10 pictures, the first one is the cover. WhatsApp takes no product without a picture.
     * @param string|null|NotGiven $code The number your business uses for it. No two products share one.
     * @param string|null|NotGiven $currency Three letters, such as `USD`. Needed with a price.
     * @param string|null|NotGiven $description The words under the product.
     * @param bool|null|NotGiven $hidden Keep it in the catalog without showing it to anybody.
     * @param float|null|NotGiven $price Such as `12.5`. A product may go without a price.
     * @param float|null|NotGiven $sale_price The lower price, in the same units as `price`.
     * @param string|null|NotGiven $url Page of the product in your shop.
     * @return Product
     */
    public function addProduct(string $device, string $name, array $pictures, string|null|NotGiven $code = NotGiven::Value, string|null|NotGiven $currency = NotGiven::Value, string|null|NotGiven $description = NotGiven::Value, bool|null|NotGiven $hidden = NotGiven::Value, float|null|NotGiven $price = NotGiven::Value, float|null|NotGiven $sale_price = NotGiven::Value, string|null|NotGiven $url = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('POST', '/v1/devices/{device}/business/products', get_defined_vars());
    }

    /**
     * Change the business profile of this number. Only the fields you send change.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string|null|NotGiven $address The street and town of the business.
     * @param bool|null|NotGiven $cart Whether people can put products in a cart and order them.
     * @param list<string>|null|NotGiven $categories The ids of what kind of business this is, as in `business.get`.
     * @param string|null|NotGiven $description What the business does, as its profile shows it.
     * @param string|null|NotGiven $email The mail address customers see.
     * @param list<NewOpening>|null|NotGiven $hours When the business is open. An empty list takes the hours away.
     * @param string|null|NotGiven $hours_note A line below the hours, such as "Closed on holidays".
     * @param float|null|NotGiven $latitude Degrees north, below zero for south.
     * @param float|null|NotGiven $longitude Degrees east, below zero for west.
     * @param string|null|NotGiven $timezone The time zone of the hours, such as `Europe/London`.
     * @param list<string>|null|NotGiven $websites The pages of the business.
     * @return Done
     */
    public function change(string $device, string|null|NotGiven $address = NotGiven::Value, bool|null|NotGiven $cart = NotGiven::Value, array|null|NotGiven $categories = NotGiven::Value, string|null|NotGiven $description = NotGiven::Value, string|null|NotGiven $email = NotGiven::Value, array|null|NotGiven $hours = NotGiven::Value, string|null|NotGiven $hours_note = NotGiven::Value, float|null|NotGiven $latitude = NotGiven::Value, float|null|NotGiven $longitude = NotGiven::Value, string|null|NotGiven $timezone = NotGiven::Value, array|null|NotGiven $websites = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/devices/{device}/business', get_defined_vars());
    }

    /**
     * Rename a collection of this number, or put products in and take them out.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $collection The id of the collection, from `business.collections`.
     * @param list<string>|NotGiven $add Ids of products to put in.
     * @param string|null|NotGiven $name The name of the collection, as customers see it.
     * @param list<string>|NotGiven $remove Ids of products to take out.
     * @return CollectionState
     */
    public function changeCollection(string $device, string $collection, array|NotGiven $add = NotGiven::Value, string|null|NotGiven $name = NotGiven::Value, array|NotGiven $remove = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/devices/{device}/business/collections/{collection}', get_defined_vars());
    }

    /**
     * Change, hide or show a product of this number. Only the fields you send change.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $product The id of the product, from `business.products`.
     * @param string|null|NotGiven $code Your own number for the product. Customers can see it.
     * @param string|null|NotGiven $currency Three letters, such as `USD` or `EUR`.
     * @param string|null|NotGiven $description An empty text takes it away. The same goes for `url` and `code`.
     * @param bool|null|NotGiven $hidden The product stays and customers do not see it.
     * @param string|null|NotGiven $name The new name of the product.
     * @param list<array{base64?: string|null, id?: string|null, mime?: string|null, name?: string|null, url?: string|null}>|null|NotGiven $pictures Takes the place of all present pictures.
     * @param float|null|NotGiven $price 0 takes the price away.
     * @param float|null|NotGiven $sale_price 0 ends the sale.
     * @param string|null|NotGiven $url A page about the product.
     * @return Product
     */
    public function changeProduct(string $device, string $product, string|null|NotGiven $code = NotGiven::Value, string|null|NotGiven $currency = NotGiven::Value, string|null|NotGiven $description = NotGiven::Value, bool|null|NotGiven $hidden = NotGiven::Value, string|null|NotGiven $name = NotGiven::Value, array|null|NotGiven $pictures = NotGiven::Value, float|null|NotGiven $price = NotGiven::Value, float|null|NotGiven $sale_price = NotGiven::Value, string|null|NotGiven $url = NotGiven::Value, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('PATCH', '/v1/devices/{device}/business/products/{product}', get_defined_vars());
    }

    /**
     * List the collections of a business with their products.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $business A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param string|null|NotGiven $after Where the next page begins, from the answer before.
     * @param int|null|NotGiven $limit 1 to 100, 20 when left out.
     * @param int|null|NotGiven $products_limit How many products of each collection, 1 to 500. 50 when left out.
     * @return Collections
     */
    public function collections(string $device, string $business, string|null|NotGiven $after = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value, int|null|NotGiven $products_limit = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/business/{business}/collections', get_defined_vars());
    }

    /**
     * Delete a collection of this number. Its products stay in the catalog.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $collection The id of the collection, from `business.collections`.
     * @return Done
     */
    public function deleteCollection(string $device, string $collection, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/business/collections/{collection}', get_defined_vars());
    }

    /**
     * Delete a product from the catalog of this number.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $product The id of the product, from `business.products`.
     * @return Done
     */
    public function deleteProduct(string $device, string $product, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/business/products/{product}', get_defined_vars());
    }

    /**
     * Read the business profile of a contact or of this number.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $business A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @return Business
     */
    public function get(string $device, string $business): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/business/{business}', get_defined_vars());
    }

    /**
     * Read what someone ordered. The order message holds the `order` id and the `token`.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $business A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param string $order The id of the order, from the message with it.
     * @param string $token The token of the order, from the same message.
     * @return Order
     */
    public function order(string $device, string $business, string $order, string $token): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/business/{business}/orders/{order}', get_defined_vars());
    }

    /**
     * List the products a business sells on WhatsApp.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $business A phone number with country code, or a WhatsApp address such as `120363025@g.us`.
     * @param string|null|NotGiven $after `next` of the previous page.
     * @param int|null|NotGiven $limit 1 to 100, 20 when left out.
     * @return Products
     */
    public function products(string $device, string $business, string|null|NotGiven $after = NotGiven::Value, int|null|NotGiven $limit = NotGiven::Value): array
    {
        return $this->gateway->call('GET', '/v1/devices/{device}/business/{business}/products', get_defined_vars());
    }

    /**
     * Remove the cover photo of the business profile, named by the id that WhatsApp gave it.
     *
     * @param string $device The id of a device, or `default` for the only one there is.
     * @param string $photo The id that WhatsApp gave the photo.
     * @return Done
     */
    public function removeCover(string $device, string $photo, ?string $idempotencyKey = null): array
    {
        return $this->gateway->call('DELETE', '/v1/devices/{device}/business/cover/{photo}', get_defined_vars());
    }
}
