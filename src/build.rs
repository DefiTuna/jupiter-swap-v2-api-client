use crate::quote::SwapMode;
use crate::route_plan_with_metadata::SwapInfo;
use crate::serde_helpers::field_as_string;
use crate::serde_helpers::option_field_as_string;
use crate::swap::{InstructionInternal, PubkeyInternal};
use serde::{Deserialize, Serialize};
use solana_program::address_lookup_table::AddressLookupTableAccount;
use solana_program::instruction::Instruction;
use solana_pubkey::Pubkey;
use std::collections::HashMap;

#[derive(Serialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
/// Full request payload sent by the client to obtain a swap quote and route plan.
pub struct BuildRequest {
    /// The mint of the token being swapped (given).
    #[serde(with = "field_as_string")]
    pub input_mint: Pubkey,
    /// The mint of the token to be received (wanted).
    #[serde(with = "field_as_string")]
    pub output_mint: Pubkey,
    /// The amount of the input or output token (depending on `swap_mode`), factoring in token decimals.
    #[serde(with = "field_as_string")]
    pub amount: u64,
    /// Public key of the user initiating the swap.
    #[serde(with = "field_as_string")]
    pub taker: Pubkey,
    /// The maximum allowed price slippage, measured in basis points (e.g., 50 for 0.5%).
    pub slippage_bps: Option<u16>,
    /// A comma-separated list of DEXes to explicitly include in the search.
    #[serde(with = "option_field_as_string")]
    pub dexes: Option<String>,
    /// A comma-separated list of DEXes to explicitly exclude from the search.
    #[serde(with = "option_field_as_string")]
    pub exclude_dexes: Option<String>,
    /// Optional platform fee to be collected (in basis points).
    pub platform_fee_bps: Option<u16>,
    /// Token account to collect platform fees. Required if platformFeeBps is positive.
    #[serde(with = "option_field_as_string")]
    pub fee_account: Option<Pubkey>,
    /// Estimates and restricts the route to fit within a max number of accounts involved. Use with caution.
    pub max_accounts: Option<u8>,
    /// Account that pays transaction fees and rent. Defaults to taker when not passed in.
    #[serde(with = "option_field_as_string")]
    pub payer: Option<Pubkey>,
    /// Whether to wrap/unwrap SOL. Defaults to true.
    pub wrap_and_unwrap_sol: Option<bool>,
    /// Public key of the token account that will be used to receive the token out of the swap. If not provided, the user's ATA will be used. If provided, we assume that the token account is already initialized.
    #[serde(with = "option_field_as_string")]
    pub destination_token_account: Option<Pubkey>,
    /// Public key of the token account that will be used to receive the token out of the swap. If not provided, the user's ATA will be used. If provided, we assume that the token account is already initialized.
    #[serde(with = "option_field_as_string")]
    pub native_destination_account: Option<Pubkey>,
    /// Slots to expiry of the blockhash
    pub blockhash_slots_to_expiry: Option<u16>,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct BlockhashWithMetadata {
    pub blockhash: Vec<u64>,
    pub last_valid_block_height: u64,
}

#[derive(Serialize, Deserialize, Debug, PartialEq, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RoutePlanV2Step {
    pub swap_info: SwapInfo,
    pub percent: f64,
    pub bps: u32,
}

#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BuildRequestResponseInternal {
    /// The mint of the token provided by the user.
    #[serde(with = "field_as_string")]
    input_mint: Pubkey,
    /// The final input amount needed for the route (may differ slightly if SwapMode::ExactOut).
    #[serde(with = "field_as_string")]
    in_amount: u64,
    /// The mint of the token to be received by the user.
    #[serde(with = "field_as_string")]
    output_mint: Pubkey,
    /// The final output amount expected from the route (may differ slightly if SwapMode::ExactIn).
    #[serde(with = "field_as_string")]
    out_amount: u64,
    /// The threshold amount on the non-fixed side of the swap. Used for validation/slippage.
    /// (e.g., minimum out for ExactIn, maximum in for ExactOut).
    #[serde(with = "field_as_string")]
    other_amount_threshold: u64,
    /// The mode used for calculating the quote (ExactIn or ExactOut).
    swap_mode: SwapMode,
    /// The slippage basis points used for the quote calculation.
    slippage_bps: u16,
    /// The detailed list of steps (swaps) that make up the final route.
    route_plan: Vec<RoutePlanV2Step>,
    compute_budget_instructions: Vec<InstructionInternal>,
    setup_instructions: Vec<InstructionInternal>,
    /// Instruction performing the action of swapping
    swap_instruction: InstructionInternal,
    cleanup_instruction: Option<InstructionInternal>,
    /// Other instructions that should be included in the transaction.
    /// Now, it should only have the Jito tip instruction.
    other_instructions: Vec<InstructionInternal>,
    addresses_by_lookup_table_address: HashMap<PubkeyInternal, Vec<PubkeyInternal>>,
    blockhash_with_metadata: BlockhashWithMetadata,
}

#[derive(Debug, Clone)]
pub struct BuildRequestResponse {
    /// The mint of the token provided by the user.
    pub input_mint: Pubkey,
    /// The final input amount needed for the route (may differ slightly if SwapMode::ExactOut).
    pub in_amount: u64,
    /// The mint of the token to be received by the user.
    pub output_mint: Pubkey,
    /// The final output amount expected from the route (may differ slightly if SwapMode::ExactIn).
    pub out_amount: u64,
    /// The threshold amount on the non-fixed side of the swap. Used for validation/slippage.
    /// (e.g., minimum out for ExactIn, maximum in for ExactOut).
    pub other_amount_threshold: u64,
    /// The mode used for calculating the quote (ExactIn or ExactOut).
    pub swap_mode: SwapMode,
    /// The slippage basis points used for the quote calculation.
    pub slippage_bps: u16,
    /// The detailed list of steps (swaps) that make up the final route.
    pub route_plan: Vec<RoutePlanV2Step>,
    pub compute_budget_instructions: Vec<Instruction>,
    pub setup_instructions: Vec<Instruction>,
    /// Instruction performing the action of swapping
    pub swap_instruction: Instruction,
    pub cleanup_instruction: Option<Instruction>,
    /// Other instructions that should be included in the transaction.
    /// Now, it should only have the Jito tip instruction.
    pub other_instructions: Vec<Instruction>,
    pub addresses_by_lookup_table_address: Vec<AddressLookupTableAccount>,
    pub blockhash_with_metadata: BlockhashWithMetadata,
}

impl From<BuildRequestResponseInternal> for BuildRequestResponse {
    fn from(value: BuildRequestResponseInternal) -> Self {
        Self {
            input_mint: value.input_mint,
            in_amount: value.in_amount,
            output_mint: value.output_mint,
            out_amount: value.out_amount,
            other_amount_threshold: value.other_amount_threshold,
            swap_mode: value.swap_mode,
            slippage_bps: value.slippage_bps,
            route_plan: value.route_plan,
            compute_budget_instructions: value.compute_budget_instructions.into_iter().map(Into::into).collect(),
            setup_instructions: value.setup_instructions.into_iter().map(Into::into).collect(),
            swap_instruction: value.swap_instruction.into(),
            cleanup_instruction: value.cleanup_instruction.map(Into::into),
            other_instructions: value.other_instructions.into_iter().map(Into::into).collect(),
            addresses_by_lookup_table_address: value
                .addresses_by_lookup_table_address
                .into_iter()
                .map(|(k, v)| AddressLookupTableAccount {
                    key: k.0,
                    addresses: v.into_iter().map(|p| p.0).collect(),
                })
                .collect(),
            blockhash_with_metadata: value.blockhash_with_metadata,
        }
    }
}
