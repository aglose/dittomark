package c3

import java.time.Month
import t02.ranges.rangeTo
import t02.ranges.rangeUntil

fun main() {
    LocalDate.of(2024, Month.MARCH, 27)..LocalDate.of(2024, Month.MARCH, 27)
    LocalDate.of(2024, Month.MARCH, 27)..<LocalDate.of(2024, Month.MARCH, 27)
}
