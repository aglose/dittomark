package app.pkg

import com.google.ai.client.generativeai.GenerativeModel

const val TOP_KEY = "AIzaSyA1234567890123456789012345678"
val TOP_VAL = "AIzaSyA1234567890123456789012345678"
const val SHORT = "AIza12345678901234567890123456"
const val OTHER_PREFIX = "BIzaSyA1234567890123456789012345678"
val notLiteral = TOP_KEY
@Suppress("SecretInSource")
const val SUPPRESSED = "AIzaSyA1234567890123456789012345678"

class Holder {
    val member = "AIzaSyA1234567890123456789012345678"
    companion object {
        const val COMPANION = "AIzaSyA1234567890123456789012345678"
    }

    fun use(param: String) {
        GenerativeModel("m", "AIzaSyA1234567890123456789012345678")
        GenerativeModel("m", "AIza12345678901234567890123456")
        GenerativeModel("m", "AIza123456789012345678901234567")
        GenerativeModel(apiKey = "AIzaSyA1234567890123456789012345678", modelName = "m")
        GenerativeModel(modelName = "m", apiKey = "AIzaSyA1234567890123456789012345678")
        GenerativeModel("m", ("AIzaSyA1234567890123456789012345678"))
        GenerativeModel("m", """AIzaSyA1234567890123456789012345678""")
        GenerativeModel("m", "AIzaSyA1234567890123456789012345678$param")
        GenerativeModel("m", "AIzaSyA12345678901234567890123456A")
        GenerativeModel("AIzaSyA1234567890123456789012345678", "x")
        val local = "AIzaSyA1234567890123456789012345678"
        GenerativeModel("m", local)
        var localVar = "AIzaSyA1234567890123456789012345678"
        GenerativeModel("m", localVar)
        val copy = local
        GenerativeModel("m", copy)
        GenerativeModel("m", param)
        GenerativeModel("m", TOP_KEY)
        GenerativeModel("m", TOP_VAL)
        GenerativeModel("m", SHORT)
        GenerativeModel("m", OTHER_PREFIX)
        GenerativeModel("m", notLiteral)
        GenerativeModel("m", SUPPRESSED)
        GenerativeModel("m", member)
        GenerativeModel("m", this.member)
        GenerativeModel("m", COMPANION)
        GenerativeModel("m", Holder.COMPANION)
        GenerativeModel("m", OTHER_FILE_KEY)
        GenerativeModel("m", Keys.IN_OBJECT)
        com.google.ai.client.generativeai.GenerativeModel("m", "AIzaSyA1234567890123456789012345678")
        val lazyModel by lazy { GenerativeModel("m", TOP_KEY) }
        GenerativeModel("m", "AIzaSyA1234567890123456789012345678", null)
    }
}

object Keys {
    const val IN_OBJECT = "AIzaSyA1234567890123456789012345678"
}
