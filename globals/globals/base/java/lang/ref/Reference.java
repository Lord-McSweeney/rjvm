package java.lang.ref;

public abstract class Reference<T> {
    private T value;

    Reference(T value) {
        this.value = value;
    }

    public T get() {
        return this.value;
    }
}
