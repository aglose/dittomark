package com.example

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Scaffold as M3Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
fun ImplicitUnused() {
    Scaffold { Text("a") }
}

@Composable
fun ImplicitUsed() {
    Scaffold { Box(Modifier.padding(it)) }
}

@Composable
fun ImplicitUsedInTemplate() {
    Scaffold { Text("$it") }
}

@Composable
fun NamedUnused() {
    Scaffold { padding -> Text("a") }
}

@Composable
fun NamedUsed() {
    Scaffold { padding -> Box(Modifier.padding(padding)) }
}

@Composable
fun TypedUnused() {
    Scaffold { padding: PaddingValues -> Text("a") }
}

@Composable
fun Underscore() {
    Scaffold { _ -> Text("a") }
}

@Composable
fun NamedArgumentUnused() {
    Scaffold(content = { innerPadding -> Text("a") })
}

@Composable
fun NamedArgumentImplicit() {
    Scaffold(topBar = { Text("t") }, content = { Text("a") })
}

@Composable
fun WithOtherArguments() {
    Scaffold(
        modifier = Modifier,
        topBar = { Text("t") },
    ) {
        Text("a")
    }
}

@Composable
fun ShadowedByInnerParameter() {
    Scaffold { padding ->
        listOf(1).forEach { padding -> Text("$padding") }
    }
}

@Composable
fun ShadowedButAlsoUsed() {
    Scaffold { padding ->
        listOf(1).forEach { padding -> Text("$padding") }
        Box(Modifier.padding(padding))
    }
}

@Composable
fun UsedInsideInnerLambda() {
    Scaffold { padding ->
        Column { Box(Modifier.padding(padding)) }
    }
}

@Composable
fun NameOfNamedArgumentCounts() {
    Scaffold { padding -> Sink(padding = 1) }
}

@Composable
fun DeclarationNameDoesNotCount() {
    Scaffold { padding ->
        val x = { padding: Int -> 1 }
        Text("a")
    }
}

@Composable
fun LocalDeclarationWithSameName() {
    Scaffold { padding ->
        fun padding() = 1
        val other = 2
        Text("a")
    }
}

@Composable
fun LabelCounts() {
    Scaffold { padding ->
        listOf(1).forEach padding@{ if (it > 1) return@padding }
    }
}

@Composable
fun FullyQualified() {
    androidx.compose.material3.Scaffold { Text("a") }
}

@Composable
fun Aliased() {
    M3Scaffold { Text("a") }
}

@Composable
fun NotALambda(content: @Composable (PaddingValues) -> Unit) {
    Scaffold(content = content)
}

@Composable
fun AnonymousFunction() {
    Scaffold(content = fun(p: PaddingValues) { Text("a") })
}

@Composable
fun LabeledLambda() {
    Scaffold content@{ Text("a") }
}

@Composable
fun ParenthesizedLambda() {
    Scaffold(content = ({ Text("a") }))
}

@Composable
fun EmptyArrow() {
    Scaffold { -> Text("a") }
}

@Composable
fun Sink(padding: Int) {
}
