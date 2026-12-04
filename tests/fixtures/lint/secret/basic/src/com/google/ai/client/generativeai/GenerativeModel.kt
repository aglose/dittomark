package com.google.ai.client.generativeai

class GenerativeModel @JvmOverloads constructor(
    val modelName: String,
    val apiKey: String,
    val generationConfig: Any? = null,
    val safetySettings: List<Any>? = null,
)
