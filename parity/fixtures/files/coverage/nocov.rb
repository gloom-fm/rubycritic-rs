class Nocov
  def a
    1
  end

  # :nocov:
  def b
    2
  end
  # :nocov:

  def c
    3
  end
end
