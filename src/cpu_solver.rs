use std::{sync::Arc, thread};

use rand::RngCore;
use sha3::{Digest, Keccak256};

pub fn cpu_solve(factory_address: &str, prefix: &str) {
    print!(
        "Solving for factory: {}, prefix: {} using CPU solver...\n",
        factory_address, prefix
    );

    let factory_address_bytes = hex::decode(
        factory_address
            .strip_prefix("0x")
            .unwrap_or(factory_address),
    )
    .expect("Invalid factory address");

    let factory_address_slice: [u8; 20] = factory_address_bytes
        .try_into()
        .expect("Invalid factory address");

    let proxy_bytecode_hash_bytes = hex::decode(crate::constants::PROXY_BYTECODE_HASH).unwrap();

    let prefix_normalized = prefix
        .strip_prefix("0x")
        .unwrap_or(prefix)
        .to_ascii_lowercase();

    let prefix_bytes = hex::decode(&prefix_normalized).expect("Invalid prefix");

    // Use all available threads
    let num_threads = num_cpus::get_physical();
    let factory_address_arc = Arc::new(factory_address_slice);
    let proxy_bytecode_hash_arc = Arc::new(proxy_bytecode_hash_bytes);
    let prefix_bytes_arc = Arc::new(prefix_bytes);

    println!("Using {} threads", num_threads);

    let mut handles = Vec::new();
    for _ in 0..num_threads {
        let factory_address = Arc::clone(&factory_address_arc);
        let proxy_bytecode_hash = Arc::clone(&proxy_bytecode_hash_arc);
        let prefix_bytes = Arc::clone(&prefix_bytes_arc);

        let handle = thread::spawn(move || {
            try_find_with_random_salt(
                &factory_address,
                proxy_bytecode_hash.as_slice(),
                prefix_bytes.as_slice(),
            );
        });
        handles.push(handle);
    }

    for handle in handles {
        let _ = handle.join();
    }

    // try_find_with_random_salt(
    //     &factory_address_slice,
    //     proxy_bytecode_hash_bytes.as_slice(),
    //     &prefix_bytes.as_slice(),
    // );
}

fn try_find_with_random_salt(
    factory_address_bytes: &[u8; 20],
    proxy_child_bytecode_hash: &[u8],
    prefix_bytes: &[u8],
) {
    let mut rng = rand::rng();
    let mut total_attempts: u64 = 0;
    let mut successful_attempts: u64 = 0;
    let mut attempts_since_last_check: u64 = 0;
    let mut last_check_time = std::time::Instant::now();

    let mut salt = [0u8; 32];
    loop {
        rng.fill_bytes(&mut salt);
        //attempts_since_last_check += 1;

        if check_address(
            factory_address_bytes,
            &salt,
            proxy_child_bytecode_hash,
            prefix_bytes,
        ) {
            successful_attempts += 1;
        }

        // let now = std::time::Instant::now();
        // let duration_since_last_log = now.duration_since(last_check_time);
        // if duration_since_last_log.as_secs() >= 10 {
        //     total_attempts += attempts_since_last_check;
        //     let checks_per_second =
        //         attempts_since_last_check as f64 / duration_since_last_log.as_secs_f64();
        //     println!(
        //         "Attempts: {}, Successful attempts: {}, Success rate: {:.6}%, checks/sec: {:.2}",
        //         total_attempts,
        //         successful_attempts,
        //         (successful_attempts as f64 / total_attempts as f64) * 100.0,
        //         checks_per_second
        //     );
        //     last_check_time = now;
        //     attempts_since_last_check = 0;
        // }
    }
}

/*
   address proxy = address(
     uint160(
       uint256(
         keccak256(
           abi.encodePacked(
             hex'ff',
             address(this),
             _salt,
             KECCAK256_PROXY_CHILD_BYTECODE
           )
         )
       )
     )
   );

   return address(
      uint160(
        uint256(
          keccak256(
            abi.encodePacked(
              hex"d6_94",
              proxy,
              hex"01"
            )
          )
        )
      )
    );
*/
fn check_address(
    factory_address_bytes: &[u8; 20],
    salt: &[u8; 32],
    proxy_child_bytecode_hash: &[u8],
    prefix_bytes: &[u8],
) -> bool {
    let mut data = Vec::new();
    data.extend_from_slice(&[0xff]);
    data.extend_from_slice(factory_address_bytes);
    data.extend_from_slice(salt);
    data.extend_from_slice(proxy_child_bytecode_hash);

    let hash = Keccak256::digest(&data);
    let proxy_address_bytes = &hash[12..]; // Take the last 20 bytes

    let mut data = Vec::new();
    data.extend_from_slice(&[0xd6, 0x94]);
    data.extend_from_slice(proxy_address_bytes);
    data.extend_from_slice(&[0x01]);

    let hash2 = Keccak256::digest(&data);
    let final_address: &[u8] = &hash2[12..];

    if final_address.starts_with(prefix_bytes) {
        let final_address_hex = hex::encode(final_address);
        println!(
            "Found matching address: 0x{}. Salt: 0x{}",
            final_address_hex,
            hex::encode(salt)
        );
        return true;
    }

    return false;
}
