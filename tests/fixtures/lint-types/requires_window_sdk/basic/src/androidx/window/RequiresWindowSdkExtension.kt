package androidx.window

@Target(AnnotationTarget.CLASS, AnnotationTarget.FUNCTION, AnnotationTarget.PROPERTY_GETTER, AnnotationTarget.PROPERTY_SETTER, AnnotationTarget.CONSTRUCTOR, AnnotationTarget.FIELD)
@Retention(AnnotationRetention.BINARY)
annotation class RequiresWindowSdkExtension(val version: Int)

open class WindowSdkExtensions {
    open val extensionVersion: Int = 0
    companion object {
        fun getInstance(): WindowSdkExtensions = WindowSdkExtensions()
    }
}
