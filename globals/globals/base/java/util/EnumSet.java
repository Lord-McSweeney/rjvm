package java.util;

public abstract class EnumSet<E extends Enum<E>> extends AbstractSet<E> {
    public static <E extends Enum<E>> EnumSet<E> noneOf(Class<E> elementType) {
        return new ConcreteEnumSet(elementType);
    }

    public static <E extends Enum<E>> EnumSet<E> allOf(Class<E> elementType) {
        ConcreteEnumSet<E> result = (ConcreteEnumSet<E>) EnumSet.noneOf(elementType);

        result.addAllVariants();

        return result;
    }

    public static <E extends Enum<E>> EnumSet<E> of(E one) {
        ConcreteEnumSet<E> result = (ConcreteEnumSet<E>) EnumSet.noneOf(one.getDeclaringClass());

        result.add(one);

        return result;
    }

    public static <E extends Enum<E>> EnumSet<E> of(E one, E two) {
        ConcreteEnumSet<E> result = (ConcreteEnumSet<E>) EnumSet.noneOf(one.getDeclaringClass());

        result.add(one);
        result.add(two);

        return result;
    }

    public static <E extends Enum<E>> EnumSet<E> of(E one, E two, E three) {
        ConcreteEnumSet<E> result = (ConcreteEnumSet<E>) EnumSet.noneOf(one.getDeclaringClass());

        result.add(one);
        result.add(two);
        result.add(three);

        return result;
    }

    public static <E extends Enum<E>> EnumSet<E> of(E one, E two, E three, E four) {
        ConcreteEnumSet<E> result = (ConcreteEnumSet<E>) EnumSet.noneOf(one.getDeclaringClass());

        result.add(one);
        result.add(two);
        result.add(three);
        result.add(four);

        return result;
    }

    public static <E extends Enum<E>> EnumSet<E> of(E one, E two, E three, E four, E five) {
        ConcreteEnumSet<E> result = (ConcreteEnumSet<E>) EnumSet.noneOf(one.getDeclaringClass());

        result.add(one);
        result.add(two);
        result.add(three);
        result.add(four);
        result.add(five);

        return result;
    }

    public static <E extends Enum<E>> EnumSet<E> of(E firstElement, E... elements) {
        ConcreteEnumSet<E> result = (ConcreteEnumSet<E>) EnumSet.noneOf(firstElement.getDeclaringClass());

        result.add(firstElement);
        for (E element : elements) {
            result.add(element);
        }

        return result;
    }
}

final class ConcreteEnumSet<E extends Enum<E>> extends EnumSet<E> {
    // The array of current variants. Variants that aren't present in the set
    // are marked by a `null`.
    Object[] variants;

    // All possible variants.
    Object[] allVariants;

    ConcreteEnumSet(Class<E> elementType) {
        this.allVariants = elementType.getEnumConstants();
        this.variants = new Object[allVariants.length];
    }

    void addAllVariants() {
        for (Object variant : this.allVariants) {
            E enumVariant = (E) variant;
            this.variants[enumVariant.ordinal()] = enumVariant;
        }
    }

    public boolean add(E variant) {
        if (variant == null) {
            throw new NullPointerException();
        }

        // TODO: type-check variant

        int ordinal = variant.ordinal();

        boolean wasMissing = this.variants[ordinal] == null;
        this.variants[ordinal] = variant;

        return wasMissing;
    }

    public int size() {
        int size = 0;

        for (int i = 0; i < this.variants.length; i ++) {
            if (this.variants[i] != null) {
                size += 1;
            }
        }

        return size;
    }

    public Iterator<E> iterator() {
        return new ConcreteEnumSetIterator<E>(this);
    }
}

final class ConcreteEnumSetIterator<E extends Enum<E>> implements Iterator<E> {
    private int nextIndex;
    private ConcreteEnumSet<E> set;

    public ConcreteEnumSetIterator(ConcreteEnumSet<E> set) {
        this.nextIndex = 0;
        this.set = set;

        this.recalculateNext();
    }

    private void recalculateNext() {
        while (true) {
            if (this.nextIndex == this.set.variants.length) {
                // At the end
                return;
            }

            if (this.set.variants[this.nextIndex] != null) {
                // Found the next one
                return;
            }

            this.nextIndex += 1;
        }
    }

    public boolean hasNext() {
        return this.nextIndex != this.set.variants.length;
    }

    public E next() {
        if (!this.hasNext()) {
            throw new NoSuchElementException();
        }

        E result = (E) this.set.variants[this.nextIndex];
        this.nextIndex += 1;
        this.recalculateNext();
        return result;
    }
}
