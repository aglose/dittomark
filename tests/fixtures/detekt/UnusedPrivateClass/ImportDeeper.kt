package com.example

import com.example.Holder2.Inner.X
import com.example.Holder2.Other
import com.other.Thing
import com.example.Holder2.Companion.InCompanion.Y
import com.example.Holder2.Named.InNamed.Z

private class TopNotImported
class Holder2 {
    private class Inner { val X = 1 }
    private class Other
    private class NotImported
    private class Othe
    companion object {
        private class InCompanion
        private class InCompanionNotImported
    }
    companion object Named {
        private class InNamed
    }
}
