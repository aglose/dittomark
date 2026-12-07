package com.example.ds

fun DsButton(onClick: () -> Unit, content: () -> Unit) {}

// The design system's own `Text`: not Material's.
fun Text(text: String) {}

annotation class Inject
