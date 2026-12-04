package com.example

import com.example.*

private class CoveredByWildcard
class Holder {
    private class NestedCovered
    fun local() {
        private class LocalNotCovered
    }
    val literal = object {
        private class InLiteralNotCovered
    }
    companion object {
        private class InCompanionCovered
    }
}
