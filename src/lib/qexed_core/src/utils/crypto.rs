// src/crypto.rs
use rsa::{RsaPrivateKey, RsaPublicKey};
use rsa::pkcs1::EncodeRsaPublicKey;
use rand::rngs::OsRng;
use rand::Rng;

/// 加密相关的功能
#[derive(Debug)]
pub struct CryptoManager {
    pub private_key: RsaPrivateKey,
    pub public_key_der: Vec<u8>,
}

impl CryptoManager {
    pub fn new() -> Self {
        let (public_key_der, private_key) = generate_rsa_keypair();
        
        Self {
            private_key,
            public_key_der,
        }
    }
    
    pub fn generate_verify_token(&self) -> Vec<u8> {
        generate_verify_token()
    }
    
    pub fn get_public_key(&self) -> &[u8] {
        &self.public_key_der
    }
}

/// 生成 RSA 密钥对
pub fn generate_rsa_keypair() -> (Vec<u8>, RsaPrivateKey) {
    let mut rng = OsRng;
    
    // 生成 2048 位的 RSA 私钥（Minecraft 标准）
    let bits = 2048;
    let private_key = RsaPrivateKey::new(&mut rng, bits)
        .expect("failed to generate a key");
    
    // 获取对应的公钥
    let public_key = private_key.to_public_key();
    
    // 将公钥编码为 DER 格式（X.509 SubjectPublicKeyInfo）
    let public_key_der = public_key.to_pkcs1_der()
        .expect("failed to encode public key")
        .as_ref().to_vec();
    
    (public_key_der, private_key)
}

/// 生成验证令牌（16字节随机数据）
pub fn generate_verify_token() -> Vec<u8> {
    let mut rng = OsRng;
    let mut token = vec![0u8; 16];
    rng.fill(&mut token[..]);
    token
}

/// 解密客户端发送的共享密钥
pub fn decrypt_shared_secret(private_key: &RsaPrivateKey, encrypted_secret: &[u8]) -> Result<Vec<u8>, rsa::errors::Error> {
    use rsa::Oaep;
    use sha1::Sha1;
    
    let padding = Oaep::new::<Sha1>();
    private_key.decrypt(padding, encrypted_secret)
}

/// 解密验证令牌
pub fn decrypt_verify_token(private_key: &RsaPrivateKey, encrypted_token: &[u8]) -> Result<Vec<u8>, rsa::errors::Error> {
    use rsa::Oaep;
    use sha1::Sha1;
    
    let padding = Oaep::new::<Sha1>();
    private_key.decrypt(padding, encrypted_token)
}