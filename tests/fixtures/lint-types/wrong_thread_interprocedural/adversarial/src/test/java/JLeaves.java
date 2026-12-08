package test.java;

import androidx.annotation.WorkerThread;

public class JLeaves {
    @WorkerThread public int w() { return 1; }
    @WorkerThread public static int sw() { return 1; }
}
