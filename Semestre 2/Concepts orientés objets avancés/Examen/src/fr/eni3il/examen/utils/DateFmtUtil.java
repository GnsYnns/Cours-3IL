package fr.eni3il.tp.utils;

import java.time.LocalDate;
import java.time.LocalTime;
import java.time.format.DateTimeFormatter;
import java.util.Locale;

public class DateFmtUtil {
    
    // Formateur pour afficher : "2 juin 1987"
    private static final DateTimeFormatter DATE_FR = DateTimeFormatter.ofPattern("d MMMM yyyy", Locale.FRANCE);
    
    // Formateur pour afficher : "09:00"
    private static final DateTimeFormatter HEURE_FR = DateTimeFormatter.ofPattern("HH:mm");

    public static String formaterDate(LocalDate date) {
        if (date == null) return "Date inconnue";
        return date.format(DATE_FR);
    }

    public static String formaterHeure(LocalTime heure) {
        if (heure == null) return "--:--";
        return heure.format(HEURE_FR);
    }
}