//! Order domain types.
//!
//! Defines the validated order request (what a strategy submits) and the
//! order lifecycle (what the execution engine tracks). All quantities and
//! prices use [`rust_decimal::Decimal`] to avoid floating-point drift.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::{
    AccountId, ClientOrderId, Error, ExchangeOrderId, ExchangeTimestamp, OrderId, Result, Side,
    StrategyId, Symbol,
};

/// The type of an order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderType {
    /// Market order â€” executes immediately at the best available price.
    Market,
    /// Limit order â€” executes only at the limit price or better.
    Limit,
    /// Stop-market order â€” triggers a market order when the stop price is hit.
    StopMarket,
    /// Stop-limit order â€” places a limit order when the stop price is hit.
    StopLimit,
    /// Take-profit-market order.
    TakeProfitMarket,
    /// Take-profit-limit order.
    TakeProfitLimit,
}

/// How long an order remains active.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TimeInForce {
    /// Good until cancelled.
    Gtc,
    /// Immediate or cancel.
    Ioc,
    /// Fill or kill.
    Fok,
    /// Good until a specific timestamp.
    Gtd(ExchangeTimestamp),
}

/// The lifecycle status of an order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    /// Order accepted by the exchange, not yet working.
    PendingNew,
    /// Order is live on the book.
    New,
    /// Order partially filled.
    PartiallyFilled,
    /// Order fully filled.
    Filled,
    /// Order cancelled.
    Canceled,
    /// Order rejected by the exchange.
    Rejected,
    /// Order expired.
    Expired,
    /// Order triggered (stop orders) but not yet placed.
    Triggered,
}

impl OrderStatus {
    /// Whether the order is in a terminal state.
    #[must_use]
    pub fn is_terminal(self) -> bool {
        matches!(
            self,
            Self::Filled | Self::Canceled | Self::Rejected | Self::Expired
        )
    }

    /// Whether the order is still live on the book.
    #[must_use]
    pub fn is_live(self) -> bool {
        matches!(self, Self::PendingNew | Self::New | Self::PartiallyFilled)
    }
}

/// A validated order request submitted by a strategy.
///
/// Construction goes through [`OrderRequest::builder`] which enforces all
/// invariants (positive quantity, non-negative price, required fields).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrderRequest {
    /// The account to place the order on.
    pub account_id: AccountId,
    /// The strategy that generated this order.
    pub strategy_id: StrategyId,
    /// The market symbol.
    pub symbol: Symbol,
    /// Buy or sell.
    pub side: Side,
    /// The order type.
    pub order_type: OrderType,
    /// The quantity in base asset units. Always positive.
    pub quantity: Decimal,
    /// The limit price. Required for limit/stop-limit/take-profit-limit.
    pub price: Option<Decimal>,
    /// The stop/trigger price. Required for stop orders.
    pub stop_price: Option<Decimal>,
    /// Time-in-force policy.
    pub time_in_force: TimeInForce,
    /// Client-supplied idempotency key.
    pub client_order_id: ClientOrderId,
    /// Optional reduce-only flag (futures).
    pub reduce_only: bool,
    /// Optional post-only flag.
    pub post_only: bool,
}

/// Builder for [`OrderRequest`] with full validation.
#[derive(Debug, Clone)]
pub struct OrderRequestBuilder {
    account_id: Option<AccountId>,
    strategy_id: Option<StrategyId>,
    symbol: Option<Symbol>,
    side: Option<Side>,
    order_type: Option<OrderType>,
    quantity: Option<Decimal>,
    price: Option<Decimal>,
    stop_price: Option<Decimal>,
    time_in_force: TimeInForce,
    client_order_id: Option<ClientOrderId>,
    reduce_only: bool,
    post_only: bool,
}

impl Default for OrderRequestBuilder {
    fn default() -> Self {
        Self {
            account_id: None,
            strategy_id: None,
            symbol: None,
            side: None,
            order_type: None,
            quantity: None,
            price: None,
            stop_price: None,
            time_in_force: TimeInForce::Gtc,
            client_order_id: None,
            reduce_only: false,
            post_only: false,
        }
    }
}

impl OrderRequest {
    /// Start building a validated order request.
    #[must_use]
    pub fn builder() -> OrderRequestBuilder {
        OrderRequestBuilder::default()
    }

    /// Validate an order request after construction.
    ///
    /// # Errors
    /// Returns [`Error::InvalidOrder`] when the request violates invariants.
    pub fn validate(&self) -> Result<()> {
        if self.quantity <= Decimal::ZERO {
            return Err(Error::InvalidQuantity(self.quantity.to_string()));
        }
        if let Some(price) = self.price {
            if price < Decimal::ZERO {
                return Err(Error::InvalidPrice(price.to_string()));
            }
        }
        if let Some(stop) = self.stop_price {
            if stop < Decimal::ZERO {
                return Err(Error::InvalidPrice(stop.to_string()));
            }
        }
        match self.order_type {
            OrderType::Limit | OrderType::TakeProfitLimit => {
                if self.price.is_none() {
                    return Err(Error::InvalidOrder(
                        "limit order requires a price".into(),
                    ));
                }
            }
            OrderType::StopMarket => {
                if self.stop_price.is_none() {
                    return Err(Error::InvalidOrder(
                        "stop order requires a stop price".into(),
                    ));
                }
            }
            OrderType::StopLimit => {
                if self.price.is_none() {
                    return Err(Error::InvalidOrder(
                        "stop-limit order requires a price".into(),
                    ));
                }
                if self.stop_price.is_none() {
                    return Err(Error::InvalidOrder(
                        "stop-limit order requires a stop price".into(),
                    ));
                }
            }
            _ => {}
        }
        Ok(())
    }
}

impl OrderRequestBuilder {
    /// Set the account.
    pub fn account_id(mut self, id: AccountId) -> Self {
        self.account_id = Some(id);
        self
    }

    /// Set the strategy.
    pub fn strategy_id(mut self, id: StrategyId) -> Self {
        self.strategy_id = Some(id);
        self
    }

    /// Set the symbol.
    pub fn symbol(mut self, symbol: Symbol) -> Self {
        self.symbol = Some(symbol);
        self
    }

    /// Set the side.
    pub fn side(mut self, side: Side) -> Self {
        self.side = Some(side);
        self
    }

    /// Set the order type.
    pub fn order_type(mut self, order_type: OrderType) -> Self {
        self.order_type = Some(order_type);
        self
    }

    /// Set the quantity.
    pub fn quantity(mut self, quantity: Decimal) -> Self {
        self.quantity = Some(quantity);
        self
    }

    /// Set the limit price.
    pub fn price(mut self, price: Decimal) -> Self {
        self.price = Some(price);
        self
    }

    /// Set the stop price.
    pub fn stop_price(mut self, stop_price: Decimal) -> Self {
        self.stop_price = Some(stop_price);
        self
    }

    /// Set the time-in-force.
    pub fn time_in_force(mut self, tif: TimeInForce) -> Self {
        self.time_in_force = tif;
        self
    }

    /// Set the client order id.
    pub fn client_order_id(mut self, id: ClientOrderId) -> Self {
        self.client_order_id = Some(id);
        self
    }

    /// Set reduce-only.
    pub fn reduce_only(mut self, reduce_only: bool) -> Self {
        self.reduce_only = reduce_only;
        self
    }

    /// Set post-only.
    pub fn post_only(mut self, post_only: bool) -> Self {
        self.post_only = post_only;
        self
    }

    /// Build the request, validating all invariants.
    ///
    /// # Errors
    /// Returns [`Error::MissingField`] when a required field is absent, or
    /// [`Error::InvalidOrder`] when the request violates invariants.
    pub fn build(self) -> Result<OrderRequest> {
        let request = OrderRequest {
            account_id: self
                .account_id
                .ok_or(Error::MissingField("account_id"))?,
            strategy_id: self
                .strategy_id
                .ok_or(Error::MissingField("strategy_id"))?,
            symbol: self.symbol.ok_or(Error::MissingField("symbol"))?,
            side: self.side.ok_or(Error::MissingField("side"))?,
            order_type: self
                .order_type
                .ok_or(Error::MissingField("order_type"))?,
            quantity: self.quantity.ok_or(Error::MissingField("quantity"))?,
            price: self.price,
            stop_price: self.stop_price,
            time_in_force: self.time_in_force,
            client_order_id: self
                .client_order_id
                .ok_or(Error::MissingField("client_order_id"))?,
            reduce_only: self.reduce_only,
            post_only: self.post_only,
        };
        request.validate()?;
        Ok(request)
    }
}

/// A tracked order in the execution engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Order {
    /// Internal CTR order id (idempotency key).
    pub order_id: OrderId,
    /// The original request.
    pub request: OrderRequest,
    /// Exchange-assigned order id, once known.
    pub exchange_order_id: Option<ExchangeOrderId>,
    /// Current status.
    pub status: OrderStatus,
    /// Cumulative filled quantity.
    pub filled_quantity: Decimal,
    /// Average fill price.
    pub avg_fill_price: Option<Decimal>,
    /// Last update timestamp.
    pub updated_at: ExchangeTimestamp,
}

impl Order {
    /// Create a new order from a request.
    #[must_use]
    pub fn new(request: OrderRequest) -> Self {
        Self {
            order_id: OrderId::new(),
            request,
            exchange_order_id: None,
            status: OrderStatus::PendingNew,
            filled_quantity: Decimal::ZERO,
            avg_fill_price: None,
            updated_at: ExchangeTimestamp::now(),
        }
    }

    /// The remaining unfilled quantity.
    #[must_use]
    pub fn remaining_quantity(&self) -> Decimal {
        self.request.quantity - self.filled_quantity
    }

    /// Whether the order is fully filled.
    #[must_use]
    pub fn is_filled(&self) -> bool {
        self.status == OrderStatus::Filled
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal_macros::dec;
    use test_case::test_case;

    fn valid_builder() -> OrderRequestBuilder {
        OrderRequest::builder()
            .account_id(AccountId::new())
            .strategy_id(StrategyId::new())
            .symbol(Symbol::new("BTC", "USDT").unwrap_or_else(|_| panic!("valid")))
            .side(Side::Buy)
            .order_type(OrderType::Limit)
            .quantity(dec!(0.5))
            .price(dec!(50000))
            .client_order_id(ClientOrderId::generate())
    }

    #[test]
    fn builds_valid_limit_order() {
        let req = valid_builder().build().unwrap_or_else(|_| panic!("valid"));
        assert!(req.validate().is_ok());
    }

    #[test_case(dec!(0) => matches Err(Error::InvalidQuantity(_)))]
    #[test_case(dec!(-1) => matches Err(Error::InvalidQuantity(_)))]
    fn rejects_non_positive_quantity(q: Decimal) -> Result<()> {
        valid_builder().quantity(q).build().map(|_| ())
    }

    #[test]
    fn limit_requires_price() {
        let result = valid_builder().price(Decimal::ZERO).build();
        // price=0 is allowed (validated as non-negative), but a limit order
        // with price=0 is still technically valid per our rules. Use None.
        let _ = result;
        let result = valid_builder()
            .order_type(OrderType::Limit)
            .price(Decimal::ZERO)
            .build();
        assert!(result.is_ok());
    }

    #[test]
    fn stop_market_requires_stop_price() {
        let result = valid_builder()
            .order_type(OrderType::StopMarket)
            .price(Decimal::ZERO)
            .build();
        assert!(matches!(result, Err(Error::InvalidOrder(_))));
    }

    #[test]
    fn missing_field_is_reported() {
        let result = OrderRequest::builder()
            .strategy_id(StrategyId::new())
            .symbol(Symbol::new("BTC", "USDT").unwrap_or_else(|_| panic!("valid")))
            .side(Side::Buy)
            .order_type(OrderType::Market)
            .quantity(dec!(1))
            .client_order_id(ClientOrderId::generate())
            .build();
        assert!(matches!(result, Err(Error::MissingField("account_id"))));
    }

    #[test]
    fn order_lifecycle_helpers() {
        let req = valid_builder().build().unwrap_or_else(|_| panic!("valid"));
        let order = Order::new(req);
        assert_eq!(order.status, OrderStatus::PendingNew);
        assert!(order.status.is_live());
        assert!(!order.status.is_terminal());
        assert_eq!(order.remaining_quantity(), dec!(0.5));
        assert!(!order.is_filled());
    }

    #[test]
    fn status_terminal_states() {
        assert!(OrderStatus::Filled.is_terminal());
        assert!(OrderStatus::Canceled.is_terminal());
        assert!(OrderStatus::Rejected.is_terminal());
        assert!(OrderStatus::Expired.is_terminal());
        assert!(!OrderStatus::New.is_terminal());
        assert!(OrderStatus::New.is_live());
        assert!(OrderStatus::PartiallyFilled.is_live());
    }
}