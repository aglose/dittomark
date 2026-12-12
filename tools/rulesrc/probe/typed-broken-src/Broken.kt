package typedprobe

val unresolvedType: Missing = true
val unresolvedInit = missingCall()
val unresolvedBoolean: Boolean = missingBoolean
fun unresolvedParam(flag: MissingFlag, ok: Boolean) {}
fun unresolvedReturn(): MissingResult = TODO()
val okFlag: Boolean = true
