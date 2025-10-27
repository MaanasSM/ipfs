const { ethers } = require("hardhat");

async function main() {
  console.log("Deploying FunctionReceipt contract...");

  const FunctionReceipt = await ethers.getContractFactory("FunctionReceipt");
  const functionReceipt = await FunctionReceipt.deploy();

  await functionReceipt.waitForDeployment();

  const address = await functionReceipt.getAddress();
  console.log("FunctionReceipt deployed to:", address);

  // Save the contract address for other services
  const fs = require('fs');
  const contractInfo = {
    address: address,
    abi: FunctionReceipt.interface.format('json')
  };
  
  fs.writeFileSync('./contract-info.json', JSON.stringify(contractInfo, null, 2));
  console.log("Contract info saved to contract-info.json");
}

main()
  .then(() => process.exit(0))
  .catch((error) => {
    console.error(error);
    process.exit(1);
  });