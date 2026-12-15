package java.util;

public abstract class AbstractQueue<E> extends AbstractCollection<E> implements Queue<E> {
    public boolean add(E e) {
        boolean offerResult = this.offer(e);
        if (!offerResult) {
            throw new IllegalStateException();
        }
        return true;
    }

    public E element() {
        E element = this.peek();

        if (element == null) {
            throw new NoSuchElementException();
        }

        return element;
    }
}
