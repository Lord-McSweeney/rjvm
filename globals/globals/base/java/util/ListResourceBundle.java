package java.util;

public abstract class ListResourceBundle extends ResourceBundle {
    public ListResourceBundle() {
    }

    protected Object handleGetObject(String key) {
        if (key == null) {
            throw new NullPointerException();
        }

        Object[][] contents = this.getContents();

        for (int i = 0; i < contents.length; i ++) {
            Object[] entry = contents[i];

            // TODO what do we do if the entry is malformed?

            String entryKey = (String) entry[0];
            Object entryValue = entry[1];

            if (entryKey.equals(key)) {
                return entryValue;
            }
        }

        return null;
    }

    protected abstract Object[][] getContents();
}
