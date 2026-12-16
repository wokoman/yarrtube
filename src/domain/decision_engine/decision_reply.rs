/// What the decision model answered for one call.
#[derive(Debug, Clone, PartialEq)]
pub struct DecisionReply {
    /// One entry per question asked, in question order.
    pub answers: Vec<DecisionAnswer>,
    pub input_tokens: u32,
    pub output_tokens: u32,
    /// What the provider charged, when it reports it.
    pub cost_usd: Option<f64>,
}

/// One question's answer: its probability of belonging, or `None` when
/// refused, another type or missing.
#[derive(Debug, Clone, PartialEq)]
pub struct DecisionAnswer {
    pub key: String,
    /// Probability of belonging, 0..=1; `None` when refused, another type or
    /// missing.
    pub probability: Option<f64>,
}
