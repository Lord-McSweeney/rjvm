package java.lang.reflect;

public final class Method extends Executable {
    private Method() { }

    public native Class<?> getDeclaringClass();

    public native String getName();

    public Class<?>[] getExceptionTypes() {
        // TODO implement
        return new Class<?>[0];
    }

    public int getParameterCount() {
        return this.getParameterTypes().length;
    }

    public native Class<?>[] getParameterTypes();

    public native int getModifiers();

    public native Class<?> getReturnType();

    public Object invoke(Object obj, Object... args) throws IllegalAccessException, IllegalArgumentException, InvocationTargetException {
        if (args == null) {
            args = new Object[0];
        }

        return this.invokeNative(obj, args);
    }

    private native Object invokeNative(Object obj, Object[] args) throws IllegalAccessException, IllegalArgumentException, InvocationTargetException;

    public void setAccessible(boolean accessible) {
        // TODO implement access control
    }
}
