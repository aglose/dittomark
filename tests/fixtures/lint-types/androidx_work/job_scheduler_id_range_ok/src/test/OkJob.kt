package test
import android.app.job.JobParameters
import android.app.job.JobService
import androidx.work.Configuration

class OkJob : JobService() {
    override fun onStartJob(params: JobParameters?): Boolean = false
    override fun onStopJob(params: JobParameters?): Boolean = false
}

fun configureWork(): Configuration {
    return Configuration.Builder()
        .setJobSchedulerJobIdRange(1000, 2000)
        .build()
}
