package test.pkg

import android.content.Context
import androidx.work.CoroutineWorker
import androidx.work.PeriodicWorkRequest
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.Worker
import androidx.work.WorkerParameters
import java.time.Duration
import java.util.concurrent.TimeUnit
import java.util.concurrent.TimeUnit.SECONDS

const val FIVE = 5L

class W(c: Context, p: WorkerParameters) : Worker(c, p) {
    override fun doWork(): Result = Result.success()
}

fun build() {
    PeriodicWorkRequest.Builder(W::class.java, 10, TimeUnit.MINUTES)
    PeriodicWorkRequest.Builder(W::class.java, 10L, TimeUnit.MINUTES)
    PeriodicWorkRequest.Builder(W::class, 14, TimeUnit.MINUTES)
    PeriodicWorkRequest.Builder(W::class.java, 900, TimeUnit.SECONDS)
    PeriodicWorkRequest.Builder(W::class.java, 899, SECONDS)
    PeriodicWorkRequest.Builder(W::class.java, Duration.ofMinutes(10))
    PeriodicWorkRequest.Builder(W::class.java, Duration.ofSeconds(60))
    PeriodicWorkRequest.Builder(repeatIntervalTimeUnit = TimeUnit.MINUTES, repeatInterval = 5, workerClass = W::class.java)
    PeriodicWorkRequest.Builder(W::class.java, FIVE, TimeUnit.MINUTES)
    PeriodicWorkRequest.Builder(W::class.java, 10, TimeUnit.MINUTES, 5, TimeUnit.MINUTES)
    PeriodicWorkRequest.Builder(W::class.java, java.time.Duration.ofMinutes(5))
    PeriodicWorkRequest.Builder(W::class.java, Duration.ofHours(0), Duration.ofMinutes(5))
    PeriodicWorkRequest.Builder(W::class.java, -1, TimeUnit.MINUTES)
    PeriodicWorkRequest.Builder(W::class.java, 1, TimeUnit.DAYS)
    PeriodicWorkRequestBuilder<W>(10, TimeUnit.MINUTES)
    PeriodicWorkRequest.Builder(W::class.java, (10), (TimeUnit.MINUTES))
    PeriodicWorkRequest.Builder(W::class.java, Duration.ofMillis(899_999L))
    PeriodicWorkRequest.Builder(W::class.java, 0x0A, TimeUnit.MINUTES)
    androidx.work.PeriodicWorkRequest.Builder(W::class.java, 3, TimeUnit.MINUTES).build()
}

fun more(other: Other) {
    PeriodicWorkRequest.Builder(W::class.java, 14, TimeUnit.HOURS)
    PeriodicWorkRequest.Builder(W::class.java, 120_000_000_000, TimeUnit.NANOSECONDS)
    PeriodicWorkRequest.Builder(W::class.java, 14 * 60 * 1000 * 1000L, TimeUnit.MICROSECONDS)
    PeriodicWorkRequest.Builder(W::class.java, Duration.ofDays(1), Duration.ofMinutes(5))
    PeriodicWorkRequest.Builder(W::class.java, Duration.ofMicros(5))
    PeriodicWorkRequest.Builder(W::class.java, repeatInterval = 14, repeatIntervalTimeUnit = TimeUnit.MINUTES)
    other.Builder(W::class.java, 1, TimeUnit.MINUTES)
    val b = PeriodicWorkRequest.Builder(W::class.java, 0, TimeUnit.DAYS).build()
}

class Other {
    fun Builder(c: Class<*>, a: Long, t: TimeUnit) {}
}

const val SIX: Long = 6
const val SEVEN_INT = 7

fun arithmetic() {
    PeriodicWorkRequest.Builder(W::class.java, 5 * 2, TimeUnit.MINUTES)
    PeriodicWorkRequest.Builder(W::class.java, 2 * 7L, TimeUnit.MINUTES)
    PeriodicWorkRequest.Builder(W::class.java, (10 - 1), TimeUnit.MINUTES)
    PeriodicWorkRequest.Builder(W::class.java, -(5), TimeUnit.MINUTES)
    PeriodicWorkRequest.Builder(W::class.java, SIX, TimeUnit.MINUTES)
    PeriodicWorkRequest.Builder(W::class.java, SIX + 1, TimeUnit.MINUTES)
    PeriodicWorkRequest.Builder(W::class.java, Duration.ofMinutes(2 * 7), TimeUnit.MINUTES)
    PeriodicWorkRequest.Builder(W::class.java, Duration.ofMinutes(2 * 7))
    PeriodicWorkRequest.Builder(W::class.java, Duration.ofMinutes(SIX))
}
