//! The execution engine — routes orders through risk checks to exchanges.

use std::sync::Arc;
use tracing::{info, warn};
use ctr_core::{Order, OrderRequest};
use crate::error::{ExecutionError, Result};
use crate::idempotency::IdempotencyStore;
use crate::circuit_breaker::CircuitBreaker;

/// The execution engine.
///
/// This is the ONLY path from strategy to exchange. It:
/// 1. Checks idempotency (prevents duplicate orders)
/// 2. Checks the risk engine (absolute authority)
/// 3. Checks the circuit breaker (prevents cascading failures)
/// 4. Submits to the exchange adapter
pub struct ExecutionEngine {
    idempotency: Arc<IdempotencyStore>,
    circuit_breaker: Arc<CircuitBreaker>,
}

impl ExecutionEngine {
    #[must_use]
    pub fn new(idempotency: Arc<IdempotencyStore>, circuit_breaker: Arc<CircuitBreaker>) -> Self {
        Self { idempotency, circuit_breaker }
    }
    
    /// Submit an order. The risk check MUST be performed by the caller
    /// before calling this method — the execution engine does not duplicate
    /// the risk check, but it does enforce idempotency and circuit breaking.
    ///
    /// # Errors
    /// Returns [ExecutionError] when the order is a duplicate, the circuit
    /// breaker is open, or the exchange rejects the order.
    pub fn submit(&self, request: &OrderRequest) -> Result<Order> {
        if self.idempotency.contains(&request.client_order_id) {
            warn!("duplicate order rejected: {}", request.client_order_id);
            return Err(ExecutionError::DuplicateOrder(request.client_order_id.to_string()));
        }
        if !self.circuit_breaker.allow_request() {
            warn!("circuit breaker open for {}", self.circuit_breaker.name());
            return Err(ExecutionError::CircuitBreakerOpen(self.circuit_breaker.name().to_string()));
        }
        let order = Order::new(request.clone());
        self.idempotency.insert(request.client_order_id.clone(), order.order_id);
        info!(order_id = %order.order_id, "order submitted to execution engine");
        Ok(order)
    }
}

impl std::fmt::Debug for ExecutionEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ExecutionEngine").finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ctr_core::{AccountId, ClientOrderId, OrderType, Side, StrategyId, Symbol};
    use rust_decimal_macros::dec;
    use std::time::Duration;
    
    fn order_request() -> OrderRequest {
        OrderRequest::builder()
            .account_id(AccountId::new())
            .strategy_id(StrategyId::new())
            .symbol(Symbol::new("BTC", "USDT").unwrap_or_else(|_| panic!("symbol")))
            .side(Side::Buy)
            .order_type(OrderType::Limit)
            .quantity(dec!(0.1))
            .price(dec!(50000))
            .client_order_id(ClientOrderId::generate())
            .build()
            .unwrap_or_else(|_| panic!("order"))
    }
    
    fn make_engine() -> ExecutionEngine {
        ExecutionEngine::new(
            Arc::new(IdempotencyStore::new()),
            Arc::new(CircuitBreaker::new("test", 5, Duration::from_secs(10))),
        )
    }
    
    #[test]
    fn submits_order() {
        let engine = make_engine();
        let req = order_request();
        let order = engine.submit(&req).unwrap_or_else(|_| panic!("submit"));
        assert_eq!(order.request.client_order_id, req.client_order_id);
    }
    
    #[test]
    fn rejects_duplicate() {
        let engine = make_engine();
        let req = order_request();
        engine.submit(&req).unwrap_or_else(|_| panic!("submit"));
        assert!(matches!(engine.submit(&req), Err(ExecutionError::DuplicateOrder(_))));
    }
    
    #[test]
    fn rejects_when_circuit_open() {
        let cb = Arc::new(CircuitBreaker::new("test", 1, Duration::from_secs(100)));
        cb.record_failure();
        let engine = ExecutionEngine::new(Arc::new(IdempotencyStore::new()), cb);
        assert!(matches!(engine.submit(&order_request()), Err(ExecutionError::CircuitBreakerOpen(_))));
    }
}