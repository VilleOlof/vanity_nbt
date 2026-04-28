# vanity_nbt

A *SNBT* parser in Rust that aims to have full **van**illa par**ity** in terms of parsing, syntax and allowed types.  

Fully supports everything outlined on the [wiki](https://minecraft.wiki/w/NBT_format#SNBT_format).  
- All Data Types
- Heterogenous lists
- Mixed Array Ints *(if smaller)*
- E Notation for Floats
- Hexadecimal *(0x)* and Binary *(0b)* Numbers
- Underscore Seperated Number
- Signedness Suffixes for Numbers
- Operations

## Usage

```rust
use vanity_nbt::snbt::*;

let input = r#"{num: 41ub, "enabled": bool(5), values: [4, 9.1d, [L; 41b, 9L], false]}"#;
let snbt = from_snbt(input).unwrap();

assert_eq!(
    snbt.compound().unwrap().get("num"),
    Some(&Value::Byte(41))
);

// print it back as snbt
println!("{snbt}");
```

## Why?

There is already ton of other NBT like crates in Rust.  
But only a very few also support **SNBT** *(Stringified NBT)*,  
And none of these crates match with how the game parses SNBT.  

Most notably, Lists in SNBT can be heterogenous *(have multiple different types in one list)*.  
All the other currently existing SNBT crates have their lists as homogeneous.  
Which is not how the game handles SNBT and makes certain patterns impossible to represent.  

There is also quite a few newer additions to SNBT *(in 1.21.5)* that these dont either support.  
Stuff like `bool(arg)`, or `uuid(string)`, `s` & `u` for signed/unsigned and more.