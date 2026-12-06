class Directives
  def a
    x = "# simplecov:disable"
    x
  end

  # simplecov:disable
  def b
    2
  end
  # simplecov:enable

  def c # simplecov:disable line
    3
  end

  # simplecov:disable branch, method
  def d
    4
  end
  # simplecov:enable branch, method

  def e
    5 # note # simplecov:disable
  end

  # simplecov:disable lines, as the category is a typo
  def f
    6
  end
  # simplecov:enable

  # simplecov : disable line,branch
  def g
    7
  end
end
