package p

import java.security.SecureRandom
import java.security.SecureRandom as Sr
import java.util.Random

class Receivers(private val ctorField: SecureRandom) {
    private val member: SecureRandom = SecureRandom()
    private val inferred = SecureRandom()
    private val nullable: SecureRandom? = null

    fun a(r: SecureRandom?, any: Any, plain: Random, other: Other) {
        r?.setSeed(1)
        r!!.setSeed(2)
        ctorField.setSeed(3)
        member.setSeed(4)
        inferred.setSeed(5)
        nullable?.setSeed(6)
        SecureRandom().setSeed(7)
        java.security.SecureRandom().setSeed(8)
        SecureRandom.getInstance("SHA1PRNG").setSeed(9)
        SecureRandom.getInstanceStrong().setSeed(10)
        Sr().setSeed(11)
        (any as SecureRandom).setSeed(12)
        (any as? SecureRandom)?.setSeed(13)
        val local = SecureRandom()
        local.setSeed(14)
        val typed: SecureRandom = SecureRandom.getInstance("SHA1PRNG")
        typed.setSeed(15)
        val fromFactory = SecureRandom.getInstance("SHA1PRNG")
        fromFactory.setSeed(16)
        val qualified: java.security.SecureRandom = local
        qualified.setSeed(17)

        plain.setSeed(20)
        Random().setSeed(21)
        val rand = Random()
        rand.setSeed(22)
        other.setSeed(23)
        (any as Random).setSeed(24)
    }
}

class Other {
    fun setSeed(seed: Long) {}
}
