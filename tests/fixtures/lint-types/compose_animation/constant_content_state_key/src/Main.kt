package com.example

import android.annotation.SuppressLint
import androidx.compose.animation.AnimatedVisibilityScope
import androidx.compose.animation.SharedTransitionLayout
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items as gridItems
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

const val CONST_KEY = "const_key"

@Composable
fun PositiveCases(
    list: List<String>,
    animatedVisibilityScope: AnimatedVisibilityScope,
) {
    SharedTransitionLayout {
        LazyColumn {
            items(list) { item ->
                Box(
                    modifier = Modifier.sharedElement(
                        rememberSharedContentState("literal"),
                        animatedVisibilityScope,
                    )
                )
            }
            items(5) { idx ->
                Box(
                    modifier = Modifier.sharedBounds(
                        rememberSharedContentState(42),
                        animatedVisibilityScope,
                    )
                )
            }
            itemsIndexed(list) { idx, item ->
                Box(
                    modifier = Modifier.sharedElement(
                        state = rememberSharedContentState(key = CONST_KEY),
                        animatedVisibilityScope = animatedVisibilityScope,
                    )
                )
            }
            items(list) { _ ->
                Box(
                    modifier = Modifier
                        .padding(8.dp)
                        .sharedElement(
                            rememberSharedContentState("a" + "b"),
                            animatedVisibilityScope,
                        )
                        .padding(4.dp)
                )
            }
            items(list) { _ ->
                Box(
                    modifier = Modifier.sharedElement(
                        this@SharedTransitionLayout.rememberSharedContentState("prefix_$CONST_KEY"),
                        animatedVisibilityScope,
                    )
                )
            }
            items(list) { _ ->
                val localConst = "local"
                Box(
                    modifier = Modifier.sharedElement(
                        rememberSharedContentState(localConst),
                        animatedVisibilityScope,
                    )
                )
            }
            items(list) { _ ->
                Box(
                    modifier = Modifier.sharedElement(
                        rememberSharedContentState(1 + 2),
                        animatedVisibilityScope,
                    )
                )
            }
            items(list) { _ ->
                Box(
                    modifier = Modifier.sharedElement(
                        rememberSharedContentState(true),
                        animatedVisibilityScope,
                    )
                )
            }
        }

        LazyRow {
            items(list) { _ ->
                Box(
                    modifier = Modifier.sharedBounds(
                        rememberSharedContentState("row", SharedContentConfig()),
                        animatedVisibilityScope,
                    )
                )
            }
        }

        LazyVerticalGrid(columns = GridCells.Fixed(2)) {
            gridItems(list) { _ ->
                Box(
                    modifier = Modifier.sharedElement(
                        rememberSharedContentState("grid"),
                        animatedVisibilityScope,
                    )
                )
            }
        }
    }
}

fun nonComposableWrapper(m: Modifier): Modifier = m

fun customItems(list: List<String>, content: @Composable (String) -> Unit) {}

@Composable
fun NegativeCases(
    list: List<String>,
    animatedVisibilityScope: AnimatedVisibilityScope,
) {
    SharedTransitionLayout {
        LazyColumn {
            // Dynamic key using item
            items(list) { item ->
                Box(
                    modifier = Modifier.sharedElement(
                        rememberSharedContentState("key-$item"),
                        animatedVisibilityScope,
                    )
                )
            }
            // Dynamic key using index
            itemsIndexed(list) { idx, _ ->
                Box(
                    modifier = Modifier.sharedBounds(
                        rememberSharedContentState(idx),
                        animatedVisibilityScope,
                    )
                )
            }
            // Stored in local variable first -> immediate parent call is not sharedElement
            items(list) { _ ->
                val state = rememberSharedContentState("literal")
                Box(modifier = Modifier.sharedElement(state, animatedVisibilityScope))
            }
            // Nested composable -> greatGrandParent is Box, not items
            items(list) { _ ->
                Box {
                    Box(
                        modifier = Modifier.sharedElement(
                            rememberSharedContentState("literal"),
                            animatedVisibilityScope,
                        )
                    )
                }
            }
            // Singular item {} call, not items / itemsIndexed
            item {
                Box(
                    modifier = Modifier.sharedElement(
                        rememberSharedContentState("literal"),
                        animatedVisibilityScope,
                    )
                )
            }
            // Modifier.then(Modifier.sharedElement(...)) -> grandParent is then (not @Composable)
            items(list) { _ ->
                Box(
                    modifier = Modifier.then(
                        Modifier.sharedElement(
                            rememberSharedContentState("literal"),
                            animatedVisibilityScope,
                        )
                    )
                )
            }
            // sharedElementWithCallerManagedVisibility is not sharedElement / sharedBounds
            items(list) { _ ->
                Box(
                    modifier = Modifier.sharedElementWithCallerManagedVisibility(
                        rememberSharedContentState("literal"),
                        visible = true,
                    )
                )
            }
            // Non-composable parent call
            items(list) { _ ->
                nonComposableWrapper(
                    Modifier.sharedElement(
                        rememberSharedContentState("literal"),
                        animatedVisibilityScope,
                    )
                )
            }
        }

        // Custom items outside androidx.*foundation*
        customItems(list) { _ ->
            Box(
                modifier = Modifier.sharedElement(
                    rememberSharedContentState("literal"),
                    animatedVisibilityScope,
                )
            )
        }
    }
}

open class OpenKeyHolder {
    open val openKey = "open"
    val getterKey: String get() = "getter"
}

@Composable
fun AdversarialKeys(
    list: List<String>,
    animatedVisibilityScope: AnimatedVisibilityScope,
    holder: OpenKeyHolder,
) {
    SharedTransitionLayout {
        LazyColumn {
            items(list) { _ ->
                Box(Modifier.sharedElement(rememberSharedContentState(CROSS_FILE_CONST), animatedVisibilityScope))
            }
            items(list) { _ ->
                Box(Modifier.sharedElement(rememberSharedContentState(CROSS_FILE_VAL), animatedVisibilityScope))
            }
            items(list) { _ ->
                Box(Modifier.sharedElement(rememberSharedContentState(CROSS_FILE_VAR), animatedVisibilityScope))
            }
            items(list) { _ ->
                Box(Modifier.sharedElement(rememberSharedContentState(holder.openKey), animatedVisibilityScope))
            }
            items(list) { _ ->
                Box(Modifier.sharedElement(rememberSharedContentState(holder.getterKey), animatedVisibilityScope))
            }
            items(list) { _ ->
                var localVar = "mutable"
                Box(Modifier.sharedElement(rememberSharedContentState(localVar), animatedVisibilityScope))
            }
            items(count = 5) { _ ->
                Box(Modifier.sharedElement(rememberSharedContentState(-1), animatedVisibilityScope))
            }
            items(list) { _ ->
                Box(Modifier.sharedElement(rememberSharedContentState('a'), animatedVisibilityScope))
            }
            items(list) { _ ->
                Box(Modifier.sharedElement(rememberSharedContentState(1.5f), animatedVisibilityScope))
            }
        }
    }
}

@Suppress("ConstantContentStateKeyInItemsCall")
@Composable
fun SuppressedKotlin(list: List<String>, animatedVisibilityScope: AnimatedVisibilityScope) {
    SharedTransitionLayout {
        LazyColumn {
            items(list) { _ ->
                Box(
                    modifier = Modifier.sharedElement(
                        rememberSharedContentState("literal"),
                        animatedVisibilityScope,
                    )
                )
            }
        }
    }
}

@SuppressLint("ConstantContentStateKeyInItemsCall")
@Composable
fun SuppressedLint(list: List<String>, animatedVisibilityScope: AnimatedVisibilityScope) {
    SharedTransitionLayout {
        LazyColumn {
            items(list) { _ ->
                Box(
                    modifier = Modifier.sharedElement(
                        rememberSharedContentState("literal"),
                        animatedVisibilityScope,
                    )
                )
            }
        }
    }
}
