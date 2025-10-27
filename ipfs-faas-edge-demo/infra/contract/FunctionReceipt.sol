// SPDX-License-Identifier: MIT
pragma solidity ^0.8.19;

contract FunctionReceipt {
    struct Receipt {
        bytes32 callCID;
        bytes32 outputCID;
        address executor;
        uint256 timestamp;
        bool verified;
    }

    mapping(bytes32 => Receipt) public receipts;
    mapping(address => uint256) public executorCounts;
    
    event ReceiptCommitted(
        bytes32 indexed callCID,
        bytes32 indexed outputCID,
        address indexed executor,
        uint256 timestamp
    );

    event ReceiptVerified(
        bytes32 indexed callCID,
        address indexed verifier
    );

    function commitReceipt(
        bytes32 callCID,
        bytes32 outputCID
    ) external {
        require(receipts[callCID].executor == address(0), "Receipt already exists");
        
        receipts[callCID] = Receipt({
            callCID: callCID,
            outputCID: outputCID,
            executor: msg.sender,
            timestamp: block.timestamp,
            verified: false
        });
        
        executorCounts[msg.sender]++;
        
        emit ReceiptCommitted(callCID, outputCID, msg.sender, block.timestamp);
    }

    function verifyReceipt(bytes32 callCID) external {
        require(receipts[callCID].executor != address(0), "Receipt does not exist");
        require(!receipts[callCID].verified, "Receipt already verified");
        
        receipts[callCID].verified = true;
        
        emit ReceiptVerified(callCID, msg.sender);
    }

    function getReceipt(bytes32 callCID) external view returns (Receipt memory) {
        return receipts[callCID];
    }

    function getExecutorCount(address executor) external view returns (uint256) {
        return executorCounts[executor];
    }
}