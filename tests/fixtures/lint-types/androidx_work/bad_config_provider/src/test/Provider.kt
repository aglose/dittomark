package test
import androidx.work.Configuration
class MyProvider : Configuration.Provider {
    override val workManagerConfiguration: Configuration
        get() = Configuration.Builder().build()
}
