@ComposableTargetMarker
annotation class ScriptMarker

fun f() {
    @ComposableTargetMarker annotation class InScriptFun
}
