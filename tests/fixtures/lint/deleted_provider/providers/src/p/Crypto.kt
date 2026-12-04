package p

import java.security.Provider
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.Cipher as C

class Crypto {
    fun reported() {
        Cipher.getInstance("AES/CBC/PKCS5PADDING", "Crypto")
        SecureRandom.getInstance("SHA1PRNG", "Crypto")
        SecureRandom.getInstance("SHA1PRNG", ("Crypto"))
        Cipher.getInstance("AES", "Cry" + "pto")
        Cipher.getInstance("AES", """Crypto""")
        Cipher.getInstance("AES", "Cr${"y"}pto")
        Cipher.getInstance("AES", "Crypto")
        javax.crypto.Cipher.getInstance("AES", "Crypto")
        java.security.SecureRandom.getInstance("SHA1PRNG", "Crypto")
        C.getInstance("AES", "Crypto")
        val cipher = Cipher.getInstance(
            "AES",
            "Crypto"
        )
    }

    fun notReported(provider: Provider, name: String) {
        Cipher.getInstance("AES", "BC")
        Cipher.getInstance("AES", "crypto")
        Cipher.getInstance("AES", "Crypto ")
        Cipher.getInstance("AES", provider)
        Cipher.getInstance("AES", name)
        Cipher.getInstance("Crypto")
        java.security.KeyStore.getInstance("x", "Crypto")
        java.security.MessageDigest.getInstance("SHA-1", "Crypto")
        Other.getInstance("AES", "Crypto")
    }
}

object Other {
    fun getInstance(a: String, b: String) {}
}

class Twice(val c: Any = Cipher.getInstance("AES", "Crypto"))
