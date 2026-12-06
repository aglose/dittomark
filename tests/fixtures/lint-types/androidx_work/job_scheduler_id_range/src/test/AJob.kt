package test
import android.app.job.JobParameters
import android.app.job.JobService

open class FirstJob : JobService() {
    override fun onStartJob(params: JobParameters?): Boolean = false
    override fun onStopJob(params: JobParameters?): Boolean = false
}
