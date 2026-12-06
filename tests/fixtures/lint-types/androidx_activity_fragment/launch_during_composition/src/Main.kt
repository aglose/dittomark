package com.example

import android.annotation.SuppressLint
import androidx.activity.compose.ManagedActivityResultLauncher
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.ActivityResultLauncher
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

@Composable
fun DirectLaunchTwoArgs() {
    val launcher = rememberLauncherForActivityResult(ActivityResultContracts.GetContent()) {}
    launcher.launch("image/*", null)
}

@Composable
fun DirectLaunchOneArg() {
    val launcher = rememberLauncherForActivityResult(ActivityResultContracts.GetContent()) {}
    launcher.launch("image/*")
}

@Composable
fun InInlineLambda(launcher: ManagedActivityResultLauncher<String, Any?>) {
    "image/*".let {
        launcher.launch(it, null)
    }
    with(launcher) {
        launch("image/*", null)
    }
    launcher.apply {
        launch(options = null, input = "image/*")
    }
}

@Composable
fun SafeCallAndNullable(launcher: ManagedActivityResultLauncher<String, Any?>?) {
    launcher?.launch("image/*", null)
}

@Composable
fun SafeEffects(launcher: ManagedActivityResultLauncher<String, Any?>) {
    SideEffect {
        launcher.launch("image/*", null)
    }
    LaunchedEffect(Unit) {
        launcher.launch("image/*", null)
    }
    val onClick = {
        launcher.launch("image/*", null)
    }
    onClick()
}

@Composable
fun ComposableLambdas(launcher: ManagedActivityResultLauncher<String, Any?>) {
    val content: @Composable () -> Unit = {
        launcher.launch("image/*", null)
    }
    val annotated = @Composable {
        launcher.launch("image/*", null)
    }
    TakesComposable {
        launcher.launch("image/*", null)
    }
    TakesNonComposable {
        launcher.launch("image/*", null)
    }
    InlineNoinline(
        inlineBlock = { launcher.launch("image/*", null) },
        noinlineBlock = { launcher.launch("image/*", null) },
        crossinlineBlock = { launcher.launch("image/*", null) },
    )
    content()
    annotated()
}

@Composable
fun TakesComposable(content: @Composable () -> Unit) {
    content()
}

fun TakesNonComposable(block: () -> Unit) {
    block()
}

inline fun InlineNoinline(
    inlineBlock: () -> Unit,
    noinline noinlineBlock: () -> Unit,
    crossinline crossinlineBlock: () -> Unit,
) {
    inlineBlock()
    noinlineBlock()
    crossinlineBlock()
}

val composableGetter: Unit
    @Composable get() {
        val launcher = rememberLauncherForActivityResult(ActivityResultContracts.GetContent()) {}
        launcher.launch("image/*", null)
    }

fun NotComposable(launcher: ManagedActivityResultLauncher<String, Any?>) {
    launcher.launch("image/*", null)
}

@Composable
fun BaseActivityResultLauncher(base: ActivityResultLauncher<String>) {
    base.launch("image/*")
    base.launch("image/*", null)
}

class CustomLauncher {
    fun launch(x: String, y: Any?) {}
}

@Composable
fun UnrelatedLaunches(scope: CoroutineScope, custom: CustomLauncher) {
    custom.launch("image/*", null)
    SideEffect {
        scope.launch {}
    }
    scope.launch {}
}

@Suppress("LaunchDuringComposition")
@Composable
fun SuppressedKotlin(launcher: ManagedActivityResultLauncher<String, Any?>) {
    launcher.launch("image/*", null)
}

@SuppressLint("LaunchDuringComposition")
@Composable
fun SuppressedLint(launcher: ManagedActivityResultLauncher<String, Any?>) {
    launcher.launch("image/*", null)
}
