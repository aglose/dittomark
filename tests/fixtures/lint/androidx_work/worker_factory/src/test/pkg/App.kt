package test.pkg

import android.app.Application
import androidx.work.Configuration
import androidx.work.WorkerFactory

class App(private val factory: WorkerFactory) : Application(), Configuration.Provider {
    override val workManagerConfiguration: Configuration
        get() = Configuration.Builder().setWorkerFactory(factory).build()
}
