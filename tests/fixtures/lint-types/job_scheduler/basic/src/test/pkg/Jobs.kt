package test.pkg

import android.annotation.SuppressLint
import android.app.Service
import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobService
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.os.IBinder
import kotlin.reflect.KClass

open class GoodJobService : JobService() {
    override fun onStartJob(params: JobParameters?): Boolean = false
    override fun onStopJob(params: JobParameters?): Boolean = false
}

class MissingPermJobService : JobService() {
    override fun onStartJob(params: JobParameters?): Boolean = false
    override fun onStopJob(params: JobParameters?): Boolean = false
}

class WrongPermJobService : JobService() {
    override fun onStartJob(params: JobParameters?): Boolean = false
    override fun onStopJob(params: JobParameters?): Boolean = false
}

class UnregisteredJobService : JobService() {
    override fun onStartJob(params: JobParameters?): Boolean = false
    override fun onStopJob(params: JobParameters?): Boolean = false
}

class SubJobService : GoodJobService()

class NotAJobService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null
}

class Outer {
    class NestedGoodJobService : JobService() {
        override fun onStartJob(params: JobParameters?): Boolean = false
        override fun onStopJob(params: JobParameters?): Boolean = false
    }

    class NestedNoPermJobService : JobService() {
        override fun onStartJob(params: JobParameters?): Boolean = false
        override fun onStopJob(params: JobParameters?): Boolean = false
    }
}

fun makeComp(ctx: Context, cls: KClass<*>): ComponentName = ComponentName(ctx, cls.java)

fun testJobs(ctx: Context) {
    JobInfo.Builder(1, makeComp(ctx, GoodJobService::class))
    JobInfo.Builder(2, makeComp(ctx, MissingPermJobService::class))
    JobInfo.Builder(3, makeComp(ctx, WrongPermJobService::class))
    JobInfo.Builder(4, makeComp(ctx, UnregisteredJobService::class))
    JobInfo.Builder(5, makeComp(ctx, NotAJobService::class))
    JobInfo.Builder(6, makeComp(ctx, SubJobService::class))

    val cn1 = makeComp(ctx, NotAJobService::class)
    JobInfo.Builder(7, cn1)

    val cn2 = makeComp(ctx, UnregisteredJobService::class)
    JobInfo.Builder(8, cn2)

    JobInfo.Builder(9, makeComp(ctx, Outer.NestedGoodJobService::class))
    JobInfo.Builder(10, makeComp(ctx, Outer.NestedNoPermJobService::class))
    JobInfo.Builder(11, makeComp(ctx, String::class))
    JobInfo.Builder(12, (makeComp(ctx, NotAJobService::class)))

    // ::class.java is a UQualifiedReferenceExpression in Kotlin UAST, not a UClassLiteralExpression,
    // so Android lint does not report it.
    JobInfo.Builder(13, ComponentName(ctx, NotAJobService::class.java))
    JobInfo.Builder(14, ComponentName(ctx, UnregisteredJobService::class.java))

    @SuppressLint("JobSchedulerService")
    val b = JobInfo.Builder(15, makeComp(ctx, UnregisteredJobService::class))
    b.build()
}
