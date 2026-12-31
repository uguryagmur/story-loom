import com.adobe.epubcheck.tool.EpubChecker;

/** Checks many books in one start of Java, which takes longer than a book. */
class CheckAll {
    public static void main(String[] books) {
        int bad = 0;
        for (String book : books) {
            System.out.println("== " + book);
            bad += new EpubChecker().run(new String[] {"--failonwarnings", book}) == 0 ? 0 : 1;
        }
        System.exit(bad == 0 ? 0 : 1);
    }
}
