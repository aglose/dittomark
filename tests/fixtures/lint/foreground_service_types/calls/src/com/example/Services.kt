package com.example

import android.app.Notification
import android.app.Service
import android.content.Intent
import android.os.IBinder
import androidx.core.app.ServiceCompat
import androidx.lifecycle.LifecycleService

class Plain : Service() {
    private val notification = Notification()

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        startForeground(1, notification)
        this.startForeground(2, notification)
        this@Plain.startForeground(3, notification)
        super.startForeground(4, notification)
        ServiceCompat.startForeground(this, 5, notification, 0)
        androidx.core.app.ServiceCompat.startForeground(this, 6, notification, 0)
        // In a lambda, and from an inner class or an anonymous object.
        notification.let { startForeground(7, it) }
        Runnable { startForeground(8, notification) }.run()
        val task = object {
            fun run() {
                startForeground(9, notification)
            }
        }
        task.run()
        return START_STICKY
    }

    inner class Starter {
        fun start() {
            startForeground(10, notification)
        }
    }

    // A method of its own by that name is a member of a service too.
    private fun startForeground(id: Int) {
        startForeground(id, notification)
    }

    fun own() {
        startForeground(11)
    }
}

class Lifecycle : LifecycleService() {
    fun start(notification: Notification) {
        startForeground(12, notification)
    }
}

// Not a service: its own startForeground.
class NotAService {
    fun startForeground(id: Int, notification: Notification) {}

    fun run(notification: Notification) {
        startForeground(13, notification)
        this.startForeground(14, notification)
    }
}

// A nested class does not see the service's members; this one has its own.
class Outer : Service() {
    override fun onBind(intent: Intent?): IBinder? = null

    class Nested {
        fun startForeground(id: Int) {}

        fun run() {
            startForeground(15)
        }
    }
}
