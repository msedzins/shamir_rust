use shamir::*;
use wasm_bindgen::prelude::*;

// Called when the wasm module is instantiated
// Can't be named "main:
//https://github.com/rustwasm/wasm-bindgen/issues/2206
#[wasm_bindgen(start)]
fn main_js() -> Result<(), JsValue> {
    set_panic_hook();

    Ok(())
}

#[wasm_bindgen]
extern {
    fn alert(s: &str);
}

#[wasm_bindgen]
pub fn get_shamir_secret(threshold: usize, share_amount: usize, secret: String) -> Vec<String> {
    let shares = sss(&secret, threshold as u8, share_amount as u8);

    let mut response = Vec::new();
    for i in 0..shares[0].1.len() {
        let share = extract_share(&shares, i as u8);
        response.push(share);
    };
    
    response
    // alert(&format!("Hello, {}!", value));
}


#[wasm_bindgen]
pub fn recover(_threshold: usize, shares: Vec<String>) -> String {
   
    let mut vec = Vec::new();
    let mut counter = 0;
    shares.iter().for_each(|s| {
        vec.push((counter as u8, s.clone()));
        counter+=1;
    });
    let mut collected_shares = collect_shares(&vec);
    
    shamir::recover(&mut collected_shares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_shamir_secret() {
        let threshold = 2;
        let share_amount = 4;
        let secret = "mysecret".to_string();

        let shares = get_shamir_secret(threshold, share_amount, secret.clone());

        assert_eq!(shares.len(), share_amount);
        
        // Recover the secret from the shares
        let recovered = crate::recover(threshold, shares.clone());
        assert_eq!(secret, recovered);

        // Recover the secret from subset of shares, should still work
        let recovered = crate::recover(threshold, shares.iter().cloned().take(2).collect());
        assert_eq!(secret, recovered);

        // Recover the secret from subset of shares, should still work
        let recovered = crate::recover(threshold, shares.iter().cloned().take(3).collect());
        assert_eq!(secret, recovered);
    }

    #[test]
    #[should_panic]
    fn test_get_shamir_secret_not_enough_shares() {
        let threshold = 2;
        let share_amount = 4;
        let secret = "mysecret".to_string();

        let shares = get_shamir_secret(threshold, share_amount, secret.clone());

         // Recover the secret from subset of shares, won't work
         let recovered = crate::recover(threshold, shares.iter().cloned().take(1).collect());
         assert_ne!(secret, recovered);
    }
}

pub fn set_panic_hook() {
    // When the `console_error_panic_hook` feature is enabled, we can call the
    // `set_panic_hook` function at least once during initialization, and then
    // we will get better error messages if our code ever panics.
    //
    // For more details see
    // https://github.com/rustwasm/console_error_panic_hook#readme
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}
