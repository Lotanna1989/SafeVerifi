use cosmwasm_std::{
    entry_point, to_binary, Addr, Binary, Deps, DepsMut, Env, MessageInfo, Response, StdResult, Uint128,
};
use cw20_base::{
    contract::{execute as cw20_execute, instantiate as cw20_instantiate, query as cw20_query},
    state::{MinterData, TokenInfo, TOKEN_INFO},
    msg::{ExecuteMsg as Cw20ExecuteMsg, InstantiateMsg as Cw20InstantiateMsg, QueryMsg as Cw20QueryMsg},
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct InstantiateMsg {
    pub name: String,
    pub symbol: String,
    pub decimals: u8,
    pub initial_balances: Vec<cw20::Cw20Coin>,
    pub mint: Option<MinterData>,
    pub marketing: Option<cw20_base::msg::InstantiateMarketingInfo>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ExecuteMsg {
    // CW20 standard messages
    Transfer { recipient: String, amount: Uint128 },
    Burn { amount: Uint128 },
    Send { contract: String, amount: Uint128, msg: Binary },
    Mint { recipient: String, amount: Uint128 },
    IncreaseAllowance { spender: String, amount: Uint128, expires: Option<cw20::Expiration> },
    DecreaseAllowance { spender: String, amount: Uint128, expires: Option<cw20::Expiration> },
    TransferFrom { owner: String, recipient: String, amount: Uint128 },
    BurnFrom { owner: String, amount: Uint128 },
    SendFrom { owner: String, contract: String, amount: Uint128, msg: Binary },
    
    // Custom SafeVerify messages
    RewardUser { user: String, amount: Uint128, reason: String },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum QueryMsg {
    // CW20 standard queries
    Balance { address: String },
    TokenInfo {},
    Minter {},
    Allowance { owner: String, spender: String },
    AllAllowances { owner: String, start_after: Option<String>, limit: Option<u32> },
    AllAccounts { start_after: Option<String>, limit: Option<u32> },
    MarketingInfo {},
    DownloadLogo {},
    
    // Custom queries
    TotalRewards {},
    UserRewards { user: String },
}

#[entry_point]
pub fn instantiate(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: InstantiateMsg,
) -> StdResult<Response> {
    let cw20_msg = Cw20InstantiateMsg {
        name: msg.name,
        symbol: msg.symbol,
        decimals: msg.decimals,
        initial_balances: msg.initial_balances,
        mint: msg.mint,
        marketing: msg.marketing,
    };

    cw20_instantiate(deps, env, info, cw20_msg)
}

#[entry_point]
pub fn execute(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    msg: ExecuteMsg,
) -> StdResult<Response> {
    match msg {
        ExecuteMsg::RewardUser { user, amount, reason } => {
            execute_reward_user(deps, env, info, user, amount, reason)
        }
        // Delegate other messages to CW20
        _ => {
            let cw20_msg = match msg {
                ExecuteMsg::Transfer { recipient, amount } => Cw20ExecuteMsg::Transfer { recipient, amount },
                ExecuteMsg::Burn { amount } => Cw20ExecuteMsg::Burn { amount },
                ExecuteMsg::Send { contract, amount, msg } => Cw20ExecuteMsg::Send { contract, amount, msg },
                ExecuteMsg::Mint { recipient, amount } => Cw20ExecuteMsg::Mint { recipient, amount },
                ExecuteMsg::IncreaseAllowance { spender, amount, expires } => {
                    Cw20ExecuteMsg::IncreaseAllowance { spender, amount, expires }
                }
                ExecuteMsg::DecreaseAllowance { spender, amount, expires } => {
                    Cw20ExecuteMsg::DecreaseAllowance { spender, amount, expires }
                }
                ExecuteMsg::TransferFrom { owner, recipient, amount } => {
                    Cw20ExecuteMsg::TransferFrom { owner, recipient, amount }
                }
                ExecuteMsg::BurnFrom { owner, amount } => Cw20ExecuteMsg::BurnFrom { owner, amount },
                ExecuteMsg::SendFrom { owner, contract, amount, msg } => {
                    Cw20ExecuteMsg::SendFrom { owner, contract, amount, msg }
                }
                _ => unreachable!(),
            };
            cw20_execute(deps, env, info, cw20_msg)
        }
    }
}

pub fn execute_reward_user(
    deps: DepsMut,
    env: Env,
    info: MessageInfo,
    user: String,
    amount: Uint128,
    reason: String,
) -> StdResult<Response> {
    // Only minter can reward users (verification contract)
    let token_info = TOKEN_INFO.load(deps.storage)?;
    if let Some(minter) = token_info.mint {
        if info.sender != minter.minter {
            return Err(cosmwasm_std::StdError::generic_err("Unauthorized"));
        }
    } else {
        return Err(cosmwasm_std::StdError::generic_err("No minter set"));
    }

    // Mint tokens to user
    let mint_msg = Cw20ExecuteMsg::Mint {
        recipient: user.clone(),
        amount,
    };

    let response = cw20_execute(deps, env, info, mint_msg)?;
    
    Ok(response
        .add_attribute("action", "reward_user")
        .add_attribute("user", user)
        .add_attribute("amount", amount.to_string())
        .add_attribute("reason", reason))
}

#[entry_point]
pub fn query(deps: Deps, env: Env, msg: QueryMsg) -> StdResult<Binary> {
    match msg {
        QueryMsg::TotalRewards {} => to_binary(&query_total_rewards(deps)?),
        QueryMsg::UserRewards { user } => to_binary(&query_user_rewards(deps, user)?),
        // Delegate other queries to CW20
        _ => {
            let cw20_msg = match msg {
                QueryMsg::Balance { address } => Cw20QueryMsg::Balance { address },
                QueryMsg::TokenInfo {} => Cw20QueryMsg::TokenInfo {},
                QueryMsg::Minter {} => Cw20QueryMsg::Minter {},
                QueryMsg::Allowance { owner, spender } => Cw20QueryMsg::Allowance { owner, spender },
                QueryMsg::AllAllowances { owner, start_after, limit } => {
                    Cw20QueryMsg::AllAllowances { owner, start_after, limit }
                }
                QueryMsg::AllAccounts { start_after, limit } => {
                    Cw20QueryMsg::AllAccounts { start_after, limit }
                }
                QueryMsg::MarketingInfo {} => Cw20QueryMsg::MarketingInfo {},
                QueryMsg::DownloadLogo {} => Cw20QueryMsg::DownloadLogo {},
                _ => unreachable!(),
            };
            cw20_query(deps, env, cw20_msg)
        }
    }
}

fn query_total_rewards(deps: Deps) -> StdResult<Uint128> {
    let token_info = TOKEN_INFO.load(deps.storage)?;
    Ok(token_info.total_supply)
}

fn query_user_rewards(deps: Deps, user: String) -> StdResult<Uint128> {
    let user_addr = deps.api.addr_validate(&user)?;
    cw20_base::state::BALANCES.may_load(deps.storage, &user_addr)
        .map(|balance| balance.unwrap_or_default())
}

// ==============================================================================
// Deployment Script
// File: scripts/deploy.js

const { CosmWasmClient, SigningCosmWasmClient } = require('@cosmjs/cosmwasm-stargate');
const { DirectSecp256k1HdWallet } = require('@cosmjs/proto-signing');
const { GasPrice } = require('@cosmjs/stargate');
const fs = require('fs');

async function deployContracts() {
    // Configuration
    const config = {
        rpcUrl: 'https://rpc.xion-testnet-1.burnt.com:443',
        chainId: 'xion-testnet-1',
        gasPrice: '0.025uxion',
        mnemonic: 'your wallet mnemonic here', // Replace with your mnemonic
        prefix: 'xion'
    };

    console.log('🚀 Starting SafeVerify contract deployment...');

    // Create wallet and signing client
    const wallet = await DirectSecp256k1HdWallet.fromMnemonic(
        config.mnemonic,
        { prefix: config.prefix }
    );

    const accounts = await wallet.getAccounts();
    const deployer = accounts[0].address;
    console.log('👤 Deployer address:', deployer);

    const signingClient = await SigningCosmWasmClient.connectWithSigner(
        config.rpcUrl,
        wallet,
        {
            gasPrice: GasPrice.fromString(config.gasPrice)
        }
    );

    // Check balance
    const balance = await signingClient.getBalance(deployer, 'uxion');
    console.log('💰 Deployer balance:', balance.amount, balance.denom);

    if (parseInt(balance.amount) < 1000000) {
        console.log('⚠️ Low balance. Visit faucet: https://faucet.burnt.com');
        return;
    }

    // Read contract bytecode
    const tokenWasm = fs.readFileSync('./artifacts/verify_token.wasm');
    const verificationWasm = fs.readFileSync('./artifacts/verification_contract.wasm');

    console.log('📦 Token contract size:', tokenWasm.length, 'bytes');
    console.log('📦 Verification contract size:', verificationWasm.length, 'bytes');

    // Deploy token contract first
    console.log('\n📤 Uploading VERIFY token contract...');
    const tokenUploadResult = await signingClient.upload(
        deployer,
        tokenWasm,
        {
            amount: [{ denom: 'uxion', amount: '10000' }],
            gas: '3000000'
        },
        'SafeVerify VERIFY Token Contract'
    );

    console.log('✅ Token contract uploaded. Code ID:', tokenUploadResult.codeId);
    console.log('🔗 Upload TX:', tokenUploadResult.transactionHash);

    // Instantiate token contract
    console.log('\n🎯 Instantiating VERIFY token...');
    const tokenInstantiateMsg = {
        name: 'SafeVerify Token',
        symbol: 'VERIFY',
        decimals: 6,
        initial_balances: [],
        mint: {
            minter: deployer, // Will be updated to verification contract later
            cap: null
        },
        marketing: {
            project: 'SafeVerify',
            description: 'Reward tokens for product verification',
            marketing: deployer
        }
    };

    const tokenInstantiateResult = await signingClient.instantiate(
        deployer,
        tokenUploadResult.codeId,
        tokenInstantiateMsg,
        'SafeVerify VERIFY Token',
        {
            amount: [{ denom: 'uxion', amount: '5000' }],
            gas: '500000'
        }
    );

    const tokenContractAddr = tokenInstantiateResult.contractAddress;
    console.log('✅ VERIFY token instantiated at:', tokenContractAddr);
    console.log('🔗 Instantiate TX:', tokenInstantiateResult.transactionHash);

    // Deploy verification contract
    console.log('\n📤 Uploading verification contract...');
    const verificationUploadResult = await signingClient.upload(
        deployer,
        verificationWasm,
        {
            amount: [{ denom: 'uxion', amount: '15000' }],
            gas: '4000000'
        },
        'SafeVerify Verification Contract'
    );

    console.log('✅ Verification contract uploaded. Code ID:', verificationUploadResult.codeId);
    console.log('🔗 Upload TX:', verificationUploadResult.transactionHash);

    // Instantiate verification contract
    console.log('\n🎯 Instantiating verification contract...');
    const verificationInstantiateMsg = {
        admin: deployer,
        token_contract: tokenContractAddr
    };

    const verificationInstantiateResult = await signingClient.instantiate(
        deployer,
        verificationUploadResult.codeId,
        verificationInstantiateMsg,
        'SafeVerify Verification Contract',
        {
            amount: [{ denom: 'uxion', amount: '5000' }],
            gas: '500000'
        }
    );

    const verificationContractAddr = verificationInstantiateResult.contractAddress;
    console.log('✅ Verification contract instantiated at:', verificationContractAddr);
    console.log('🔗 Instantiate TX:', verificationInstantiateResult.transactionHash);

    // Update token minter to verification contract
    console.log('\n🔄 Updating token minter to verification contract...');
    const updateMinterMsg = {
        update_minter: {
            new_minter: verificationContractAddr
        }
    };

    const updateMinterResult = await signingClient.execute(
        deployer,
        tokenContractAddr,
        updateMinterMsg,
        {
            amount: [{ denom: 'uxion', amount: '3000' }],
            gas: '200000'
        },
        'Update VERIFY token minter'
    );

    console.log('✅ Token minter updated');
    console.log('🔗 Update TX:', updateMinterResult.transactionHash);

    // Save deployment info
    const deploymentInfo = {
        network: 'xion-testnet-1',
        deployer,
        contracts: {
            token: {
                address: tokenContractAddr,
                codeId: tokenUploadResult.codeId,
                instantiateTx: tokenInstantiateResult.transactionHash
            },
            verification: {
                address: verificationContractAddr,
                codeId: verificationUploadResult.codeId,
                instantiateTx: verificationInstantiateResult.transactionHash
            }
        },
        deployedAt: new Date().toISOString(),
        explorerUrls: {
            token: `https://explorer.burnt.com/xion-testnet-1/address/${tokenContractAddr}`,
            verification: `https://explorer.burnt.com/xion-testnet-1/address/${verificationContractAddr}`
        }
    };

    fs.writeFileSync('./deployment.json', JSON.stringify(deploymentInfo, null, 2));

    console.log('\n🎉 Deployment completed successfully!');
    console.log('📄 Deployment info saved to deployment.json');
    console.log('\n📋 Contract Addresses:');
    console.log('   VERIFY Token:', tokenContractAddr);
    console.log('   Verification:', verificationContractAddr);
    console.log('\n🌐 Explorer Links:');
    console.log('   Token:', deploymentInfo.explorerUrls.token);
    console.log('   Verification:', deploymentInfo.explorerUrls.verification);
    
    return deploymentInfo;
}

// Run deployment
if (require.main === module) {
    deployContracts()
        .then(() => {
            console.log('\n✅ All done! Update your XionService with the contract addresses.');
            process.exit(0);
        })
        .catch((error) => {
            console.error('❌ Deployment failed:', error);
            process.exit(1);
        });
}

module.exports = { deployContracts };