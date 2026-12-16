package javax.lang.model;

public enum SourceVersion {
    RELEASE_0,
    RELEASE_1,
    RELEASE_2,
    RELEASE_3,
    RELEASE_4,
    RELEASE_5,
    RELEASE_6,
    RELEASE_7,
    RELEASE_8;

    public static boolean isKeyword(CharSequence name) {
        String stringified = name.toString();

        // TODO there are a lot more

        switch(stringified) {
            case "true":
            case "false":
            case "null":

            case "if":
            case "else":
            case "for":
            case "switch":
            case "case":
            case "default":
            case "while":
            case "continue":
            case "break":
            case "throw":
            case "try":
            case "catch":
            case "finally":
            case "return":

            case "package":
            case "class":
            case "interface":

            case "instanceof":
            case "new":

            case "extends":
            case "implements":
            case "throws":

            case "this":
            case "super":

            case "import":

            case "public":
            case "protected":
            case "private":
            case "abstract":
            case "static":
            case "final":
            case "native":
            case "synchronized":

            case "boolean":
            case "byte":
            case "char":
            case "double":
            case "float":
            case "int":
            case "long":
            case "short":
            case "void":
                return true;

            default:
                return false;
        }
    }

    public static boolean isIdentifier(CharSequence name) {
        String stringified = name.toString();

        if (name.length() == 0) {
            return false;
        }

        // TODO we need to deal with surrogate pairs...

        char firstCharacter = name.charAt(0);
        if (!Character.isJavaIdentifierStart(firstCharacter)) {
            return false;
        }

        int nameLength = name.length();
        for (int i = 1; i < nameLength; i ++) {
            char character = name.charAt(i);
            if (!Character.isJavaIdentifierPart(character)) {
                return false;
            }
        }

        return true;
    }

    public static boolean isName(CharSequence name) {
        String stringified = name.toString();

        int sectionBeginIndex = 0;
        for (int i = 0; i < stringified.length(); i ++) {
            // TODO should probably handle surrogate pairs...
            if (stringified.charAt(i) == '.') {
                String section = stringified.substring(sectionBeginIndex, i);

                if (!SourceVersion.isIdentifier(section) || SourceVersion.isKeyword(section)) {
                    return false;
                }

                sectionBeginIndex = i;
            }
        }

        return true;
    }
}
