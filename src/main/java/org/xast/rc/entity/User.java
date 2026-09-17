package org.xast.rc.entity;

import java.util.UUID;

import org.hibernate.annotations.UuidGenerator;

import jakarta.persistence.*;
import lombok.Getter;
import lombok.NoArgsConstructor;

@Entity
@Table (name = "assets")
@Getter 
@NoArgsConstructor 
public class User {
    @Id 
    @GeneratedValue
    @UuidGenerator 
    private UUID id;
    private String name;
}