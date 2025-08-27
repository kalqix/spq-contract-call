#![no_main]
sp1_zkvm::entrypoint!(main);

use alloy_primitives::{address, Address, Bytes, B256};
use alloy_sol_macro::sol;
use alloy_sol_types::SolValue;
use sp1_cc_client_executor::{io::EvmSketchInput, ClientExecutor, ContractInput};

sol! {
    /// Part of the SimpleStaking interface
    interface IKalqiXBridge {
        function depositVsRoot(uint32 depositNumber) external view returns(bytes32 rootHash);
    }
}

/// Address of the SimpleStaking contract on Ethereum Sepolia.
const CONTRACT: Address = address!("15ee8BA8f1EEEDBBcd9E7bE2F7C905D002CEf286");//REPLACE THIS WITH 14d836e08b5c27637F9724cFB33F377A20d68383 FOR SEPOLIA TESTING

pub fn main() {
    // Read the state sketch from stdin. Use this during the execution in order to
    // access Ethereum state.
    let state_sketch_bytes = sp1_zkvm::io::read::<Vec<u8>>();
    let state_sketch = bincode::deserialize::<EvmSketchInput>(&state_sketch_bytes).unwrap();


    let executor = ClientExecutor::eth(&state_sketch).unwrap();

    let deposit_count = 1;
    // Set up the call to `verifySigned`.
    let verify_signed_call = ContractInput::new_call(
        CONTRACT,
        Address::default(),
        IKalqiXBridge::depositVsRootCall { depositNumber: deposit_count },
    );

    // Execute the call.
    let public_vals = executor.execute(verify_signed_call).unwrap();

    // Commit the result.
    sp1_zkvm::io::commit_slice(&public_vals.abi_encode());
}
