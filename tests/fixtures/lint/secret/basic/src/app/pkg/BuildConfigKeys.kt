package app.pkg

import com.google.ai.client.generativeai.GenerativeModel

const val BC_KEY = "AIzaSyA1234567890123456789012345678"

fun useBuildConfigKey() {
    GenerativeModel("m", BC_KEY)
    GenerativeModel("m", "AIzaSyA1234567890123456789012345678")
}
