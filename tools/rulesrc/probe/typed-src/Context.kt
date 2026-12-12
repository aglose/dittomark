package typedprobe

context(flag: Boolean)
fun withContext(count: Int) {}

context(isOn: Boolean, label: String)
val contextProperty: Int get() = 1
