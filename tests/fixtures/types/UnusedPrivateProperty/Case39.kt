package c39

expect class OAuthClientSettings {
    actual val environment: Int
}
actual class OAuthClientSettings() {
    private var _environment: Int = -1
    actual val environment: Int
        get() = _environment

    fun configure(environment: Int) {
        _environment = environment
    }
}
