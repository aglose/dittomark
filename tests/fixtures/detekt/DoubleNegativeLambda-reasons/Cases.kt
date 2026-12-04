package reasons

// A configured reason is the message's last sentence; an entry without one says
// "Rewrite in the positive.", the default names included.
fun f(l: List<Int>, n: Int) {
    l.none { it != 0 }
    n.takeUnless { it != 0 }
    l.filterNot { it != 0 }
    l.dropWhile { it != 0 }
    l.takeWhile { it != 0 }
}
