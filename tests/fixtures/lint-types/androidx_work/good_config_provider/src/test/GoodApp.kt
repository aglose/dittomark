package test
import android.app.Application
import androidx.work.Configuration

abstract class AbstractApp : Application()
class GoodApp : AbstractApp(), Configuration.Provider {
    override val workManagerConfiguration: Configuration
        get() = Configuration.Builder().build()
}
