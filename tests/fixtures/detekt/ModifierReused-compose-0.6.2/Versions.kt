package com.example

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

// 0.6.2: `Modifier.then(modifier)` is rooted at `Modifier`, so it is not a use of the parameter.
// 0.6.3 on: `.then(...)` arguments are scanned.
@Composable
fun LoadingSkeleton(modifier: Modifier = Modifier) {
    Column(modifier = modifier) {
        Box(modifier = Modifier.then(modifier))
    }
}

// Before 0.6.8: the argument is not deparenthesized, so `(modifier)` is not a use.
@Composable
fun Parens(modifier: Modifier = Modifier) {
    Column(modifier = modifier) {
        Box(modifier = (modifier))
    }
}

// Before 0.6.8: `.then((modifier))` is not a use either.
@Composable
fun ThenParens(modifier: Modifier = Modifier) {
    Column(modifier = modifier) {
        Box(modifier = Modifier.padding().then((modifier)))
    }
}

// Every version: plain reuse.
@Composable
fun Plain(modifier: Modifier = Modifier) {
    Column(modifier = modifier) {
        Box(modifier = modifier)
    }
}

// 0.6.2: a call is skipped when any modifier name it uses is a lambda's parameter
// (`isAnyShadowed`); 0.6.3 on: only when every one is (`isFullyShadowed`).
@Composable
fun Partial(modifier: Modifier = Modifier) {
    val alias = modifier.padding()
    Column(modifier = modifier) {
        Scope { modifier: Modifier ->
            Row(modifier = modifier, other = alias)
        }
    }
}

// 0.6.2: an alias made from a lambda's own `modifier` counts as an alias of the parameter;
// 0.6.3 on: names shadowed in a nested block are not looked for there.
@Composable
fun AliasInShadow(modifier: Modifier = Modifier) {
    Column(modifier = modifier) {
        Scope { modifier: Modifier ->
            val inner = modifier.padding()
            Box(modifier = inner)
        }
    }
}

// 0.6.2: ModifierNotUsedAtRoot knows no shadowing; 0.6.3 on: a fully shadowed call is skipped.
@Composable
fun NotRootShadow(modifier: Modifier = Modifier) {
    Column {
        Scope { modifier: Modifier ->
            Box(modifier = modifier)
        }
    }
}

// ModifierNotUsedAtRoot reports the first argument using a modifier (0.6.2), or the first whose
// modifier is not shadowed (0.6.3 on).
@Composable
fun NotRootPick(modifier: Modifier = Modifier) {
    val alias = modifier.padding()
    Column {
        Scope { modifier: Modifier ->
            Row(modifier = modifier, other = alias)
        }
    }
}

// The backwards walk of ModifierReused: up to 0.6.2 a shadowed use counts too.
@Composable
fun WalkShadowed(modifier: Modifier = Modifier) {
    Column(modifier = modifier) {
        Scope { modifier: Modifier ->
            Box(modifier = modifier)
            Row(modifier = Modifier.then(modifier))
        }
        Box(modifier = modifier.padding())
    }
}

@Composable
fun Scope(content: @Composable (Modifier) -> Unit) {
    content(Modifier)
}

fun Modifier.padding(): Modifier = this
