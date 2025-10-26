// SafeVerify Verification Contract for XION
// File: contracts/verification/src/contract.rs

use cosmwasm_std::{
    entry_point, to_binary, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult,
    Addr, Uint128, Timestamp, Order,
};
use cw_storage_plus::{Item, Map};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct VerificationRecord {
    pub id: u64,
    pub user_address: Addr,
    pub product_id: String,
    pub barcode: String,
    pub trust_score: u8,
    pub timestamp: Timestamp,
    pub is_verified: bool,
    pub tx_hash: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct InstantiateMsg {
    pub admin: Option<String>,
    pub token_contract: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExecuteMsg {
    RecordVerification {
        product_id: String,
        barcode: String,
        trust_score: u8,
        is_verified: bool,
    },
    UpdateAdmin {
        new_admin: String,
    },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum QueryMsg {
    GetVerification { id: u64 },
    UserVerifications { user: String, start_after: Option<u64>, limit: Option<u32> },
    ProductVerifications { barcode: String },
    Stats {},
    Config {},
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Config {
    pub admin: Addr,
    pub token_contract: Addr,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
pub struct Stats {
    pub total_verifications: u64,
    pub verified_products: u64,
    pub total_users: u64,
}

// Storage
const CONFIG: Item<Config> = Item::new("config");
const NEXT_ID: Item<u64> = Item::new("next_id");
const VERIFICATIONS: Map<u64, VerificationRecord> = Map::new("verifications");
const USER_VERIFICATIONS: Map<&Addr, Vec<u64>> = Map::new("user_verifications");
const PRODUCT_VERIFICATIONS: Map<&str, Vec<u64>> = Map::new("product_verifications");
const STATS: Item<Stats> = Item::new("stats");

#[entry_point]
pub fn instantiate(
    deps: DepsMut,
    _env: Env,
    info: MessageInfo,
    msg: InstantiateMsg,
) -> StdResult<Response> {
    let admin = msg.admin.unwrap_or_else(|| info.sender.to_string());
    let admin_addr = deps.api.addr_validate(&admin)?;
    let token_contract = deps.api.addr_validate(&msg.token_contract)?;

    let config = Config {
        admin: admin_addr,
        token_contract,
    };

    CONFIG.save(deps.storage, &config)?;
    NEXT_ID.save(deps.storage, &1u64)?;
    STATS.save(deps.storage, &Stats {
        total_verifications: 0,
        verified_products: 0,
        total_users: 0,
    })?;

    Ok(Response::new()
        .add_attribute("method", "instantiate")
        .add_attribute("admin", admin)
        .add_attribute("token_contract", msg.token_contract))
}

#[entry_point]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> StdResult<Response> {
    match msg {
        ExecuteMsg::RecordVerification {
            product_id,
            barcode,
            trust_score,
            is_verified,
        } => execute_record_verification(deps, env, info, product_id, barcode, trust_score, is_verified),
        ExecuteMsg::UpdateAdmin { new_admin } => execute_update_admin(deps, info, new_admin),
    }
}

pub fn execute_record_verification(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    product_id: String,
    barcode: String,
    trust_score: u8,
    is_verified: bool,
) -> StdResult<Response> {
    // Get next ID
    let id = NEXT_ID.load(deps.storage)?;
    NEXT_ID.save(deps.storage, &(id + 1))?;

    // Create verification record
    let record = VerificationRecord {
        id,
        user_address: info.sender.clone(),
        product_id: product_id.clone(),
        barcode: barcode.clone(),
        trust_score,
        timestamp: env.block.time,
        is_verified,
        tx_hash: env.transaction.unwrap_or_default().index.to_string(),
    };

    // Save verification
    VERIFICATIONS.save(deps.storage, id, &record)?;

    // Update user verifications
    let mut user_verifications = USER_VERIFICATIONS
        .may_load(deps.storage, &info.sender)?
        .unwrap_or_default();
    user_verifications.push(id);
    USER_VERIFICATIONS.save(deps.storage, &info.sender, &user_verifications)?;

    // Update product verifications
    let mut product_verifications = PRODUCT_VERIFICATIONS
        .may_load(deps.storage, &barcode)?
        .unwrap_or_default();
    product_verifications.push(id);
    PRODUCT_VERIFICATIONS.save(deps.storage, &barcode, &product_verifications)?;

    // Update stats
    let mut stats = STATS.load(deps.storage)?;
    stats.total_verifications += 1;
    if is_verified {
        stats.verified_products += 1;
    }
    if user_verifications.len() == 1 {
        stats.total_users += 1;
    }
    STATS.save(deps.storage, &stats)?;

    let mut response = Response::new()
        .add_attribute("method", "record_verification")
        .add_attribute("verification_id", id.to_string())
        .add_attribute("user", info.sender.to_string())
        .add_attribute("product_id", product_id)
        .add_attribute("barcode", barcode)
        .add_attribute("trust_score", trust_score.to_string())
        .add_attribute("is_verified", is_verified.to_string());

    // Mint reward tokens if verified
    if is_verified {
        let config = CONFIG.load(deps.storage)?;
        let token_reward = if trust_score >= 90 { 15 } else if trust_score >= 70 { 10 } else { 5 };
        
        response = response.add_message(cosmwasm_std::WasmMsg::Execute {
            contract_addr: config.token_contract.to_string(),
            msg: to_binary(&cw20::Cw20ExecuteMsg::Mint {
                recipient: info.sender.to_string(),
                amount: Uint128::from(token_reward as u128),
            })?,
            funds: vec![],
        });
        
        response = response.add_attribute("tokens_minted", token_reward.to_string());
    }

    Ok(response)
}

pub fn execute_update_admin(
    deps: DepsMut,
    info: MessageInfo,
    new_admin: String,
) -> StdResult<Response> {
    let mut config = CONFIG.load(deps.storage)?;
    
    // Only admin can update admin
    if info.sender != config.admin {
        return Err(cosmwasm_std::StdError::generic_err("Unauthorized"));
    }

    config.admin = deps.api.addr_validate(&new_admin)?;
    CONFIG.save(deps.storage, &config)?;

    Ok(Response::new()
        .add_attribute("method", "update_admin")
        .add_attribute("new_admin", new_admin))
}

#[entry_point]
pub fn query(deps: Deps, _env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::GetVerification { id } => to_binary(&query_verification(deps, id)?),
        QueryMsg::UserVerifications { user, start_after, limit } => {
            to_binary(&query_user_verifications(deps, user, start_after, limit)?)
        }
        QueryMsg::ProductVerifications { barcode } => {
            to_binary(&query_product_verifications(deps, barcode)?)
        }
        QueryMsg::Stats {} => to_binary(&query_stats(deps)?),
        QueryMsg::Config {} => to_binary(&query_config(deps)?),
    }
}

fn query_verification(deps: Deps, id: u64) -> StdResult<VerificationRecord> {
    VERIFICATIONS.load(deps.storage, id)
}

fn query_user_verifications(
    deps: Deps,
    user: String,
    start_after: Option<u64>,
    limit: Option<u32>,
) -> StdResult<Vec<VerificationRecord>> {
    let user_addr = deps.api.addr_validate(&user)?;
    let verification_ids = USER_VERIFICATIONS.may_load(deps.storage, &user_addr)?
        .unwrap_or_default();

    let limit = limit.unwrap_or(10) as usize;
    let start = start_after.unwrap_or(0) as usize;

    let verifications: Result<Vec<_>, _> = verification_ids
        .iter()
        .skip(start)
        .take(limit)
        .map(|&id| VERIFICATIONS.load(deps.storage, id))
        .collect();

    verifications
}

fn query_product_verifications(deps: Deps, barcode: String) -> StdResult<Vec<VerificationRecord>> {
    let verification_ids = PRODUCT_VERIFICATIONS.may_load(deps.storage, &barcode)?
        .unwrap_or_default();

    let verifications: Result<Vec<_>, _> = verification_ids
        .iter()
        .map(|&id| VERIFICATIONS.load(deps.storage, id))
        .collect();

    verifications
}

fn query_stats(deps: Deps) -> StdResult<Stats> {
    STATS.load(deps.storage)
}

fn query_config(deps: Deps) -> StdResult<Config> {
    CONFIG.load(deps.storage)
}
