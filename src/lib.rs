#![cfg_attr(not(feature = "export-abi"), no_main)]
#![cfg_attr(not(feature = "export-abi"), no_std)]

extern crate alloc;
use alloc::vec::Vec;
use alloc::string::String;
use stylus_sdk::prelude::*;
use stylus_sdk::storage::*;

sol_storage! {
    #[entrypoint]
    pub struct RPGInventory {
        // Storage for items (mapping from index to Item)
        items: StorageMap<u64, StorageItem>,
        // Current number of items
        item_count: StorageU64,
        // Maximum slots
        max_slots: StorageU64,
        // Cached total value for gas efficiency
        total_value: StorageU64,
    }

    pub struct StorageItem {
        name: StorageString,
        item_type: StorageU8,
        value: StorageU64,
    }
}

// Item type enum for external calls
#[repr(u8)]
#[derive(Clone, Copy)]
pub enum ItemType {
    Weapon = 0,
    Armor = 1,
    Potion = 2,
}

// Public struct for returning item data
#[derive(Clone)]
pub struct Item {
    pub name: String,
    pub item_type: u8,
    pub value: u64,
}

// Error messages
const ERR_FULL: &[u8] = b"inventory is full";
const ERR_INDEX: &[u8] = b"index out of bounds";
const ERR_TYPE: &[u8] = b"invalid item type";

#[public]
impl RPGInventory {
    /// Initialize the inventory with max slots
    pub fn initialize(&mut self, max_slots: u64) {
        self.max_slots.set(max_slots);
        self.item_count.set(0);
        self.total_value.set(0);
    }

    /// Add an item to the inventory
    pub fn add_item(&mut self, name: String, item_type: u8, value: u64) -> Result<bool, Vec<u8>> {
        // Validate item type
        if item_type > 2 {
            return Err(ERR_TYPE.to_vec());
        }

        // Check if inventory is full
        if self.is_full() {
            return Err(ERR_FULL.to_vec());
        }

        let count = self.item_count.get();
        
        // Create and store the item
        let mut item = self.items.setter(count);
        item.name.set_str(&name);
        item.item_type.set(item_type);
        item.value.set(value);
        
        // Update state
        self.item_count.set(count + 1);
        let current_total = self.total_value.get();
        self.total_value.set(current_total + value);
        
        Ok(true)
    }

    /// Remove an item by index and return it
    pub fn remove_item(&mut self, index: u64) -> Result<Item, Vec<u8>> {
        let count = self.item_count.get();
        
        if index >= count {
            return Err(ERR_INDEX.to_vec());
        }
        
        // Get the item to remove
        let item_storage = self.items.get(index).ok_or(ERR_INDEX)?;
        let item = Item {
            name: item_storage.name.get_string(),
            item_type: item_storage.item_type.get(),
            value: item_storage.value.get(),
        };
        
        // Shift items left if not the last one
        if index < count - 1 {
            for i in index..count - 1 {
                let next = self.items.get(i + 1).ok_or(ERR_INDEX)?;
                let mut current = self.items.setter(i);
                current.name.set_str(&next.name.get_string());
                current.item_type.set(next.item_type.get());
                current.value.set(next.value.get());
            }
        }
        
        // Clear the last slot
        self.items.delete(count - 1);
        
        // Update state
        self.item_count.set(count - 1);
        let current_total = self.total_value.get();
        self.total_value.set(current_total - item.value);
        
        Ok(item)
    }

    /// Get an item by index (view function)
    pub fn get_item(&self, index: u64) -> Result<Item, Vec<u8>> {
        let item_storage = self.items.get(index).ok_or(ERR_INDEX)?;
        
        Ok(Item {
            name: item_storage.name.get_string(),
            item_type: item_storage.item_type.get(),
            value: item_storage.value.get(),
        })
    }

    /// Check if inventory is full
    pub fn is_full(&self) -> bool {
        self.item_count.get() >= self.max_slots.get()
    }

    /// Get total value of all items
    pub fn total_value(&self) -> u64 {
        self.total_value.get()
    }

    /// Get current item count
    pub fn item_count(&self) -> u64 {
        self.item_count.get()
    }

    /// Get max slots
    pub fn max_slots(&self) -> u64 {
        self.max_slots.get()
    }

    /// Get all items (gas intensive - use with caution)
    pub fn get_all_items(&self) -> Vec<Item> {
        let count = self.item_count.get();
        let mut items = Vec::with_capacity(count as usize);
        
        for i in 0..count {
            if let Some(item_storage) = self.items.get(i) {
                items.push(Item {
                    name: item_storage.name.get_string(),
                    item_type: item_storage.item_type.get(),
                    value: item_storage.value.get(),
                });
            }
        }
        
        items
    }
}

// ABI Export
#[cfg(feature = "export-abi")]
fn main() {
    stylus_sdk::export_abi! {
        fn add_item(name: String, item_type: u8, value: u64) -> bool;
        fn remove_item(index: u64) -> Item;
        fn get_item(index: u64) -> Item;
        fn is_full() -> bool;
        fn total_value() -> u64;
        fn item_count() -> u64;
        fn max_slots() -> u64;
        fn get_all_items() -> Vec<Item>;
    }
}

// Unit tests
#[cfg(test)]
mod tests {
    use super::*;
    use stylus_sdk::testing::*;
    
    #[test]
    fn test_initialize() {
        let mut contract = RPGInventory::default();
        contract.initialize(5);
        
        assert_eq!(contract.max_slots(), 5);
        assert_eq!(contract.item_count(), 0);
        assert_eq!(contract.total_value(), 0);
        assert!(!contract.is_full());
    }
    
    #[test]
    fn test_add_item() {
        let mut contract = RPGInventory::default();
        contract.initialize(3);
        
        let result = contract.add_item(
            String::from("Iron Sword"),
            ItemType::Weapon as u8,
            100
        );
        
        assert!(result.is_ok());
        assert_eq!(contract.item_count(), 1);
        assert_eq!(contract.total_value(), 100);
    }
    
    #[test]
    fn test_inventory_full() {
        let mut contract = RPGInventory::default();
        contract.initialize(2);
        
        // Add first item
        contract.add_item(String::from("Sword"), ItemType::Weapon as u8, 50).unwrap();
        // Add second item
        contract.add_item(String::from("Shield"), ItemType::Armor as u8, 30).unwrap();
        // Try to add third item (should fail)
        let result = contract.add_item(String::from("Potion"), ItemType::Potion as u8, 10);
        
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), ERR_FULL.to_vec());
    }
    
    #[test]
    fn test_remove_item() {
        let mut contract = RPGInventory::default();
        contract.initialize(3);
        
        contract.add_item(String::from("Sword"), ItemType::Weapon as u8, 50).unwrap();
        
        let removed = contract.remove_item(0);
        assert!(removed.is_ok());
        
        let item = removed.unwrap();
        assert_eq!(item.name, "Sword");
        assert_eq!(item.item_type, ItemType::Weapon as u8);
        assert_eq!(item.value, 50);
        assert_eq!(contract.item_count(), 0);
        assert_eq!(contract.total_value(), 0);
    }
    
    #[test]
    fn test_get_item() {
        let mut contract = RPGInventory::default();
        contract.initialize(3);
        
        contract.add_item(String::from("Sword"), ItemType::Weapon as u8, 50).unwrap();
        
        let item = contract.get_item(0);
        assert!(item.is_ok());
        
        let item = item.unwrap();
        assert_eq!(item.name, "Sword");
        assert_eq!(item.item_type, ItemType::Weapon as u8);
        assert_eq!(item.value, 50);
        
        let invalid = contract.get_item(1);
        assert!(invalid.is_err());
    }
    
    #[test]
    fn test_total_value() {
        let mut contract = RPGInventory::default();
        contract.initialize(3);
        
        contract.add_item(String::from("Sword"), ItemType::Weapon as u8, 50).unwrap();
        contract.add_item(String::from("Shield"), ItemType::Armor as u8, 30).unwrap();
        contract.add_item(String::from("Potion"), ItemType::Potion as u8, 20).unwrap();
        
        assert_eq!(contract.total_value(), 100);
    }
    
    #[test]
    fn test_is_full() {
        let mut contract = RPGInventory::default();
        contract.initialize(1);
        
        assert!(!contract.is_full());
        
        contract.add_item(String::from("Sword"), ItemType::Weapon as u8, 50).unwrap();
        
        assert!(contract.is_full());
    }
    
    #[test]
    fn test_get_all_items() {
        let mut contract = RPGInventory::default();
        contract.initialize(3);
        
        contract.add_item(String::from("Sword"), ItemType::Weapon as u8, 50).unwrap();
        contract.add_item(String::from("Shield"), ItemType::Armor as u8, 30).unwrap();
        
        let items = contract.get_all_items();
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].name, "Sword");
        assert_eq!(items[1].name, "Shield");
    }
}