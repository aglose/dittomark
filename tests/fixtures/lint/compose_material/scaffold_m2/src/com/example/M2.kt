package com.example

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.padding
import androidx.compose.material.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
fun M2ImplicitUnused() {
    Scaffold { Text("a") }
}

@Composable
fun M2ImplicitUsed() {
    Scaffold { Box(Modifier.padding(it)) }
}

@Composable
fun M2NamedUnused() {
    Scaffold(topBar = { Text("t") }) { innerPadding -> Text("a") }
}

@Composable
fun M2NamedUsed() {
    Scaffold { innerPadding -> Box(Modifier.padding(innerPadding)) }
}

@Composable
fun M2ContentArgument() {
    Scaffold(content = { p: PaddingValues -> Text("a") })
}

@Composable
fun M2DestructuredIsSkipped() {
    Scaffold { (a, b) -> Text("a") }
}

@Composable
fun M2InnerExplicitItShadows() {
    Scaffold { listOf(1).forEach { it -> Text("$it") } }
}

@Composable
fun M2BothScaffolds() {
    androidx.compose.material.Scaffold { Text("a") }
    androidx.compose.material3.Scaffold { Text("b") }
}

@Composable
fun M2Backticks() {
    Scaffold { `padding` -> Text("$padding") }
}

@Composable
fun M2SafeCallReceiverIsNotTheFunction(x: Any?) {
    x?.Scaffold { Text("a") }
}

@Composable
fun M2ItInsideLambdaWithoutParameters() {
    // `Column`'s content takes no parameter, so `it` is still the Scaffold's.
    Scaffold { Column { Box(Modifier.padding(it)) } }
}
