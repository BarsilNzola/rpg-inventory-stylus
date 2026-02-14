const { ethers } = require('ethers');

// Contract ABI
const ABI = [
    "function initialize(uint256 maxSlots)",
    "function addItem(string name, uint8 itemType, uint256 value) returns (bool)",
    "function removeItem(uint256 index) returns (tuple(string name, uint8 itemType, uint256 value))",
    "function getItem(uint256 index) view returns (tuple(string name, uint8 itemType, uint256 value))",
    "function isFull() view returns (bool)",
    "function totalValue() view returns (uint256)",
    "function itemCount() view returns (uint256)",
    "function maxSlots() view returns (uint256)",
    "function getAllItems() view returns (tuple(string name, uint8 itemType, uint256 value)[])"
];

const ItemType = {
    Weapon: 0,
    Armor: 1,
    Potion: 2
};

async function main() {
    const contractAddress = process.argv[2];
    if (!contractAddress) {
        console.error("Please provide contract address: node interact.js <CONTRACT_ADDRESS>");
        process.exit(1);
    }

    const provider = new ethers.JsonRpcProvider('https://sepolia-rollup.arbitrum.io/rpc');
    const wallet = new ethers.Wallet(process.env.PRIVATE_KEY, provider);
    const contract = new ethers.Contract(contractAddress, ABI, wallet);

    console.log("RPG Inventory System - Interaction Script");
    console.log("===========================================\n");

    // Initialize with 5 slots
    console.log("Initializing inventory with 5 slots...");
    let tx = await contract.initialize(5);
    await tx.wait();
    console.log("Inventory initialized\n");

    // Add 5 items
    console.log("Adding 5 items...");
    const items = [
        { name: "Iron Sword", type: ItemType.Weapon, value: 50 },
        { name: "Steel Armor", type: ItemType.Armor, value: 100 },
        { name: "Health Potion", type: ItemType.Potion, value: 25 },
        { name: "Wooden Shield", type: ItemType.Armor, value: 30 },
        { name: "Fire Scroll", type: ItemType.Weapon, value: 75 }
    ];

    for (const item of items) {
        tx = await contract.addItem(item.name, item.type, item.value);
        await tx.wait();
        console.log(`  Added: ${item.name}`);
    }

    // Check if full
    const isFull = await contract.isFull();
    console.log(`\nInventory full: ${isFull}`);

    // Try to add 6th item (should fail)
    console.log("\nAttempting to add 6th item...");
    try {
        tx = await contract.addItem("Magic Ring", ItemType.Armor, 200);
        await tx.wait();
        console.log("  Unexpected success!");
    } catch (error) {
        console.log("  Expected error: Inventory full");
    }

    // Get all items
    const allItems = await contract.getAllItems();
    console.log("\nCurrent items:");
    allItems.forEach((item, i) => {
        const type = Object.keys(ItemType).find(k => ItemType[k] === item.itemType);
        console.log(`  [${i}] ${item.name} (${type}) - ${item.value} gold`);
    });

    // Remove item at index 2
    console.log("\nRemoving item at index 2...");
    const removed = await contract.removeItem(2);
    console.log(`  Removed: ${removed.name}`);

    // Get updated items
    const updatedItems = await contract.getAllItems();
    console.log("\nUpdated items:");
    updatedItems.forEach((item, i) => {
        const type = Object.keys(ItemType).find(k => ItemType[k] === item.itemType);
        console.log(`  [${i}] ${item.name} (${type}) - ${item.value} gold`);
    });

    // Total value
    const total = await contract.totalValue();
    console.log(`\nTotal value: ${total} gold`);
}

main().catch(console.error);