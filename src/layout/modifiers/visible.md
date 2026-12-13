It is an `Option` of the view, so a stack pushes nothing for it, not
even a gap, and focus and taps pass it by. Write it last: a modifier
after it wraps the `Option`, and a padding keeps its room round
nothing.
